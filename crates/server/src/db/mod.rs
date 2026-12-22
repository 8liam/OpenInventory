//! The SQLite store: the cache, storage unit contents, value history, Steam inventory history,
//! tracked accounts, item notes and the watchlist.
//!
//! The file, its schema and every value in it are the ones the TypeScript server used, so a user
//! can go from one to the other and back.

mod account_store;
mod history;
mod open;
mod schema;
#[cfg(test)]
mod tests;
mod types;
mod user_data;

use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
use std::{fs, io};

use oi_steam::GcItem;
use oi_steam::accounts::StoredUnit;
use rusqlite::{Connection, OptionalExtension, params};

use crate::clock::{Clock, millis};
use crate::sync::lock;

pub use types::{SnapshotKey, ValueSnapshot, WatchlistRow};

pub(crate) const DB_FILE: &str = "openinventory.db";

#[derive(Debug, thiserror::Error)]
pub enum DbError {
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error("a stored value could not be read or written: {0}")]
    Json(#[from] serde_json::Error),
    #[error("integrity check failed: {0}")]
    Damaged(String),
}

type Result<T> = std::result::Result<T, DbError>;

/// Every call blocks; see [`crate::blocking`].
pub struct Database {
    connection: Mutex<Connection>,
    clock: Arc<dyn Clock>,
    history_version: AtomicU64,
}

impl Database {
    /// Opens the database in `data_dir`, creating both as needed. It closes when dropped.
    pub fn open(data_dir: &Path, clock: Arc<dyn Clock>) -> Result<Self> {
        fs::create_dir_all(data_dir)?;
        let connection = open::open_or_recover(&data_dir.join(DB_FILE), clock.now_ms())?;
        Ok(Self {
            connection: Mutex::new(connection),
            clock,
            history_version: AtomicU64::new(0),
        })
    }

    fn connection(&self) -> MutexGuard<'_, Connection> {
        lock(&self.connection)
    }

    /// Runs one statement and returns how many rows it changed.
    fn execute(&self, sql: &str, params: impl rusqlite::Params) -> Result<usize> {
        Ok(self.connection().prepare_cached(sql)?.execute(params)?)
    }

    /// The first row, if there is one.
    fn first<T>(
        &self,
        sql: &str,
        params: impl rusqlite::Params,
        read: impl FnOnce(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<Option<T>> {
        let connection = self.connection();
        let mut statement = connection.prepare_cached(sql)?;
        Ok(statement.query_row(params, read).optional()?)
    }

    fn list<T, C: FromIterator<T>>(
        &self,
        sql: &str,
        params: impl rusqlite::Params,
        read: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
    ) -> Result<C> {
        let connection = self.connection();
        let mut statement = connection.prepare_cached(sql)?;
        Ok(statement
            .query_map(params, read)?
            .collect::<rusqlite::Result<C>>()?)
    }

    /// The cached value, unless it is older than `max_age`.
    pub fn cached(&self, key: &str, max_age: Duration) -> Result<Option<String>> {
        let oldest = self.clock.now_ms().saturating_sub(millis(max_age));
        self.first(
            "SELECT value FROM cache WHERE key = ? AND fetched_at >= ?",
            params![key, oldest],
            |row| row.get(0),
        )
    }

    /// Returns stale values too; used as a fallback when a source is down.
    pub fn cached_stale(&self, key: &str) -> Result<Option<String>> {
        self.first("SELECT value FROM cache WHERE key = ?", [key], |row| {
            row.get(0)
        })
    }

    pub fn set_cached(&self, key: &str, value: &str) -> Result<()> {
        self.execute(
            "INSERT INTO cache (key, value, fetched_at) VALUES (?, ?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value, fetched_at = excluded.fetched_at",
            params![key, value, self.clock.now_ms()],
        )?;
        Ok(())
    }

    /// Rewrites a cached value in a smaller form without making it look newly fetched.
    pub fn replace_cached(&self, key: &str, value: &str) -> Result<()> {
        self.execute("UPDATE cache SET value = ? WHERE key = ?", [value, key])?;
        Ok(())
    }

    pub fn save_unit(
        &self,
        steam_id: &str,
        unit_id: &str,
        item_count: u32,
        items: &[Arc<GcItem>],
    ) -> Result<()> {
        self.execute(
            "INSERT INTO unit_contents (steam_id, unit_id, item_count, items_json, loaded_at) VALUES (?, ?, ?, ?, ?) ON CONFLICT(steam_id, unit_id) DO UPDATE SET item_count = excluded.item_count, items_json = excluded.items_json, loaded_at = excluded.loaded_at",
            params![steam_id, unit_id, item_count, serde_json::to_string(items)?, self.clock.now_ms()],
        )?;
        Ok(())
    }

    /// Every stored unit of the account. One whose items can't be read is left out with a
    /// warning, as if it had never been loaded: Steam still has it.
    pub fn load_units(&self, steam_id: &str) -> Result<Vec<StoredUnit>> {
        let rows: Vec<(String, u32, String)> = self.list(
            "SELECT unit_id, item_count, items_json FROM unit_contents WHERE steam_id = ?",
            [steam_id],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )?;
        Ok(rows
            .into_iter()
            .filter_map(|(unit_id, item_count, items)| {
                let items = serde_json::from_str(&items)
                    .inspect_err(
                        |error| tracing::warn!(%unit_id, %error, "stored unit is unreadable"),
                    )
                    .ok()?;
                Some(StoredUnit {
                    unit_id,
                    item_count,
                    items,
                })
            })
            .collect())
    }

    /// Forgets the account's units that are not in `keep_ids`.
    pub fn prune_units(&self, steam_id: &str, keep_ids: &[&str]) -> Result<()> {
        let stored: Vec<String> = self.list(
            "SELECT unit_id FROM unit_contents WHERE steam_id = ?",
            [steam_id],
            |row| row.get(0),
        )?;
        for unit_id in stored.iter().filter(|id| !keep_ids.contains(&id.as_str())) {
            self.execute(
                "DELETE FROM unit_contents WHERE steam_id = ? AND unit_id = ?",
                [steam_id, unit_id],
            )?;
        }
        Ok(())
    }

    pub fn clear_units(&self, steam_id: &str) -> Result<()> {
        self.execute("DELETE FROM unit_contents WHERE steam_id = ?", [steam_id])?;
        Ok(())
    }

    /// Goes up whenever [`Self::save_history_events`] adds rows; lets callers drop what they
    /// derived from the old ones.
    pub fn history_version(&self) -> u64 {
        self.history_version.load(Ordering::Acquire)
    }
}

//! What the user entered: tracked accounts, item notes and the watchlist.

use std::collections::HashMap;

use oi_core::accounts::types::{Account, AccountLabel};
use oi_core::watchlist::types::WatchlistAddedPrice;
use rusqlite::params;

use super::{Database, Result, WatchlistRow};

impl Database {
    /// Tracked accounts, oldest first. Their rows in the other tables are keyed by the same
    /// SteamID.
    pub fn list_accounts(&self) -> Result<Vec<Account>> {
        self.list(
            "SELECT steam_id, label, added_at FROM accounts ORDER BY added_at, rowid",
            [],
            |row| {
                let label: Option<String> = row.get(1)?;
                Ok(Account {
                    steam_id: row.get(0)?,
                    label: label.as_deref().and_then(AccountLabel::parse),
                    added_at: row.get(2)?,
                })
            },
        )
    }

    /// Registers an account; does nothing when it is already tracked (its label is kept).
    pub fn add_account(&self, steam_id: &str) -> Result<()> {
        self.execute(
            "INSERT OR IGNORE INTO accounts (steam_id, label, added_at) VALUES (?, NULL, ?)",
            params![steam_id, self.clock.now_ms()],
        )?;
        Ok(())
    }

    /// Returns false when the account isn't tracked.
    pub fn set_account_label(&self, steam_id: &str, label: Option<AccountLabel>) -> Result<bool> {
        let changed = self.execute(
            "UPDATE accounts SET label = ? WHERE steam_id = ?",
            params![label.map(AccountLabel::as_str), steam_id],
        )?;
        Ok(changed > 0)
    }

    /// Stops tracking an account. Its history stays in the database and reattaches if it is
    /// added again.
    pub fn remove_account(&self, steam_id: &str) -> Result<()> {
        self.execute("DELETE FROM accounts WHERE steam_id = ?", [steam_id])?;
        Ok(())
    }

    /// Notes the user attached to this account's items, by item id. Notes outlive re-syncs.
    pub fn load_item_notes(&self, steam_id: &str) -> Result<HashMap<String, String>> {
        self.list(
            "SELECT item_id, note FROM item_notes WHERE steam_id = ?",
            [steam_id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
    }

    /// Stores the note, or removes it when `note` is `None`.
    pub fn set_item_note(&self, steam_id: &str, item_id: &str, note: Option<&str>) -> Result<()> {
        match note {
            None => self.execute(
                "DELETE FROM item_notes WHERE steam_id = ? AND item_id = ? AND 1 = 0",
                [steam_id, item_id],
            )?,
            Some(note) => self.execute(
                "INSERT INTO item_notes (steam_id, item_id, note, updated_at) VALUES (?, ?, ?, ?) ON CONFLICT(steam_id, item_id) DO UPDATE SET note = excluded.note, updated_at = excluded.updated_at",
                params![steam_id, item_id, note, self.clock.now_ms()],
            )?,
        };
        Ok(())
    }

    /// The global watchlist, oldest first.
    pub fn list_watchlist(&self) -> Result<Vec<WatchlistRow>> {
        self.list(
            "SELECT market_hash_name, added_at, added_price, added_currency, added_marketplace FROM watchlist ORDER BY added_at, rowid",
            [],
            |row| {
                let price: Option<f64> = row.get(2)?;
                let scope: (Option<String>, Option<String>) = (row.get(3)?, row.get(4)?);
                Ok(WatchlistRow {
                    market_hash_name: row.get(0)?,
                    added_at: row.get(1)?,
                    added_price: price.zip(scope.0.zip(scope.1)).map(
                        |(price, (currency, marketplace))| WatchlistAddedPrice {
                            price,
                            currency,
                            marketplace,
                        },
                    ),
                })
            },
        )
    }

    pub fn has_watchlist_entry(&self, market_hash_name: &str) -> Result<bool> {
        let present = self.first(
            "SELECT 1 AS present FROM watchlist WHERE market_hash_name = ?",
            [market_hash_name],
            |_| Ok(()),
        )?;
        Ok(present.is_some())
    }

    /// Adds the entry and returns true; returns false and keeps the original row when it is
    /// already listed.
    pub fn add_watchlist_entry(
        &self,
        market_hash_name: &str,
        added_price: Option<&WatchlistAddedPrice>,
    ) -> Result<bool> {
        let added = self.execute(
            "INSERT OR IGNORE INTO watchlist (market_hash_name, added_at, added_price, added_currency, added_marketplace) VALUES (?, ?, ?, ?, ?)",
            params![
                market_hash_name,
                self.clock.now_ms(),
                added_price.map(|added| added.price),
                added_price.map(|added| &added.currency),
                added_price.map(|added| &added.marketplace),
            ],
        )?;
        Ok(added > 0)
    }

    /// Does nothing when the name isn't listed.
    pub fn remove_watchlist_entry(&self, market_hash_name: &str) -> Result<()> {
        self.execute(
            "DELETE FROM watchlist WHERE market_hash_name = ?",
            [market_hash_name],
        )?;
        Ok(())
    }

    pub fn count_watchlist(&self) -> Result<u32> {
        let total = self.first("SELECT COUNT(*) AS total FROM watchlist", [], |row| {
            row.get(0)
        })?;
        Ok(total.unwrap_or_default())
    }
}

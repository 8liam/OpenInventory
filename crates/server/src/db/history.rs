//! Value snapshots and the Steam inventory history.

use std::sync::atomic::Ordering;

use rusqlite::params;

use super::{Database, Result, SnapshotKey, ValueSnapshot};
use crate::cases::types::{HistoryEvent, HistoryProgress};
use crate::clock::millis;
use crate::config::server_limits::SNAPSHOT_RETENTION;

impl Database {
    /// Stores the snapshot, replacing one taken at the same moment, and drops those past the
    /// retention limit.
    pub fn add_snapshot(&self, key: SnapshotKey<'_>, snapshot: &ValueSnapshot) -> Result<()> {
        self.execute(
            "INSERT OR REPLACE INTO value_snapshots (steam_id, currency, taken_at, total_value, inventory_value, storage_value, item_count) VALUES (?, ?, ?, ?, ?, ?, ?)",
            params![
                key.steam_id,
                key.currency,
                snapshot.taken_at,
                snapshot.total_value,
                snapshot.inventory_value,
                snapshot.storage_value,
                snapshot.item_count,
            ],
        )?;
        self.execute(
            "DELETE FROM value_snapshots WHERE taken_at < ?",
            [self.clock.now_ms() - millis(SNAPSHOT_RETENTION)],
        )?;
        Ok(())
    }

    pub fn last_snapshot_at(&self, key: SnapshotKey<'_>) -> Result<Option<i64>> {
        let latest = self.first(
            "SELECT MAX(taken_at) AS taken_at FROM value_snapshots WHERE steam_id = ? AND currency = ?",
            [key.steam_id, key.currency],
            |row| row.get::<_, Option<i64>>(0),
        )?;
        Ok(latest.flatten())
    }

    /// The series, oldest first.
    pub fn list_snapshots(&self, key: SnapshotKey<'_>) -> Result<Vec<ValueSnapshot>> {
        self.list(
            "SELECT taken_at, total_value, inventory_value, storage_value, item_count FROM value_snapshots WHERE steam_id = ? AND currency = ? ORDER BY taken_at",
            [key.steam_id, key.currency],
            |row| {
                Ok(ValueSnapshot {
                    taken_at: row.get(0)?,
                    total_value: row.get(1)?,
                    inventory_value: row.get(2)?,
                    storage_value: row.get(3)?,
                    item_count: row.get(4)?,
                })
            },
        )
    }

    /// Stores events not seen before and returns how many were new. All or none are stored.
    pub fn save_history_events(&self, steam_id: &str, events: &[HistoryEvent]) -> Result<usize> {
        let mut connection = self.connection();
        let transaction = connection.transaction()?;
        let mut added = 0;
        {
            let mut insert = transaction.prepare_cached(
                "INSERT OR IGNORE INTO history_events (steam_id, event_id, occurred_at, event_json) VALUES (?, ?, ?, ?)",
            )?;
            for event in events {
                let json = serde_json::to_string(event)?;
                added += insert.execute(params![steam_id, event.id, event.occurred_at, json])?;
            }
        }
        transaction.commit()?;
        if added > 0 {
            self.history_version.fetch_add(1, Ordering::Release);
        }
        Ok(added)
    }

    pub fn has_history_event(&self, steam_id: &str, event_id: &str) -> Result<bool> {
        let present = self.first(
            "SELECT 1 AS present FROM history_events WHERE steam_id = ? AND event_id = ?",
            [steam_id, event_id],
            |_| Ok(()),
        )?;
        Ok(present.is_some())
    }

    /// Every stored event, newest first.
    pub fn load_history_events(&self, steam_id: &str) -> Result<Vec<HistoryEvent>> {
        let rows: Vec<String> = self.list(
            "SELECT event_json FROM history_events WHERE steam_id = ? ORDER BY occurred_at DESC, event_id DESC",
            [steam_id],
            |row| row.get(0),
        )?;
        let events = rows.iter().map(|json| serde_json::from_str(json));
        Ok(events.collect::<serde_json::Result<_>>()?)
    }

    pub fn load_history_progress(&self, steam_id: &str) -> Result<Option<HistoryProgress>> {
        let state: Option<String> = self.first(
            "SELECT state_json FROM history_sync WHERE steam_id = ?",
            [steam_id],
            |row| row.get(0),
        )?;
        Ok(state.map(|json| serde_json::from_str(&json)).transpose()?)
    }

    pub fn save_history_progress(&self, steam_id: &str, state: &HistoryProgress) -> Result<()> {
        self.execute(
            "INSERT INTO history_sync (steam_id, state_json) VALUES (?, ?) ON CONFLICT(steam_id) DO UPDATE SET state_json = excluded.state_json",
            [steam_id, &serde_json::to_string(state)?],
        )?;
        Ok(())
    }
}

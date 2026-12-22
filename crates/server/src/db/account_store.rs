//! What the accounts and their Steam gateways use of the database.

use std::sync::Arc;

use oi_core::accounts::types::{Account, AccountLabel};
use oi_steam::GcItem;
use oi_steam::accounts::{AccountStore, StoreError, StoredUnit};

use super::{Database, DbError};

impl From<DbError> for StoreError {
    fn from(error: DbError) -> Self {
        Self::new(error)
    }
}

type Result<T> = std::result::Result<T, StoreError>;

/// Every method is the inherent one of the same name.
impl AccountStore for Database {
    fn cached_stale(&self, key: &str) -> Result<Option<String>> {
        Ok(self.cached_stale(key)?)
    }

    fn set_cached(&self, key: &str, value: &str) -> Result<()> {
        Ok(self.set_cached(key, value)?)
    }

    fn save_unit(
        &self,
        steam_id: &str,
        unit_id: &str,
        item_count: u32,
        items: &[Arc<GcItem>],
    ) -> Result<()> {
        Ok(self.save_unit(steam_id, unit_id, item_count, items)?)
    }

    fn load_units(&self, steam_id: &str) -> Result<Vec<StoredUnit>> {
        Ok(self.load_units(steam_id)?)
    }

    fn prune_units(&self, steam_id: &str, keep_ids: &[&str]) -> Result<()> {
        Ok(self.prune_units(steam_id, keep_ids)?)
    }

    fn clear_units(&self, steam_id: &str) -> Result<()> {
        Ok(self.clear_units(steam_id)?)
    }

    fn list_accounts(&self) -> Result<Vec<Account>> {
        Ok(self.list_accounts()?)
    }

    fn add_account(&self, steam_id: &str) -> Result<()> {
        Ok(self.add_account(steam_id)?)
    }

    fn set_account_label(&self, steam_id: &str, label: Option<AccountLabel>) -> Result<bool> {
        Ok(self.set_account_label(steam_id, label)?)
    }

    fn remove_account(&self, steam_id: &str) -> Result<()> {
        Ok(self.remove_account(steam_id)?)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use oi_steam::accounts::{LEGACY_SESSION_FILE, SessionStore, bootstrap_accounts};
    use rusqlite::Connection;
    use tempfile::TempDir;

    use super::super::{DB_FILE, SnapshotKey};
    use super::*;
    use crate::test_support::{STEAM_ID, TestClock};

    const COOLDOWN: &str = "1234567890123";

    /// A data directory as the single-account version left it: old schema, rows, `session.json`.
    fn legacy_dir() -> TempDir {
        let dir = tempfile::tempdir().unwrap();
        let raw = Connection::open(dir.path().join(DB_FILE)).unwrap();
        raw.execute_batch(&format!(
            "CREATE TABLE cache (key TEXT PRIMARY KEY, value TEXT NOT NULL, fetched_at INTEGER NOT NULL);
            CREATE TABLE unit_contents (steam_id TEXT NOT NULL, unit_id TEXT NOT NULL, item_count INTEGER NOT NULL, items_json TEXT NOT NULL, loaded_at INTEGER NOT NULL, PRIMARY KEY (steam_id, unit_id));
            CREATE TABLE value_snapshots (steam_id TEXT NOT NULL, currency TEXT NOT NULL, taken_at INTEGER NOT NULL, total_value REAL NOT NULL, inventory_value REAL NOT NULL, storage_value REAL NOT NULL, item_count INTEGER NOT NULL, PRIMARY KEY (steam_id, currency, taken_at));
            CREATE TABLE history_events (steam_id TEXT NOT NULL, event_id TEXT NOT NULL, occurred_at INTEGER NOT NULL, event_json TEXT NOT NULL, PRIMARY KEY (steam_id, event_id));
            CREATE TABLE history_sync (steam_id TEXT PRIMARY KEY, state_json TEXT NOT NULL);
            INSERT INTO value_snapshots VALUES ('{STEAM_ID}', 'USD', 1000, 5, 3, 2, 7);
            INSERT INTO unit_contents VALUES ('{STEAM_ID}', '42', 1, '[]', 1);
            INSERT INTO cache VALUES ('steam-login-cooldown-until', '{COOLDOWN}', 1);"
        ))
        .unwrap();
        let session = format!(r#"{{"refreshToken":"t","accountName":"a","steamId":"{STEAM_ID}"}}"#);
        fs::write(dir.path().join(LEGACY_SESSION_FILE), session).unwrap();
        dir
    }

    #[test]
    fn upgrading_keeps_every_existing_row_and_gives_the_existing_account_its_data() {
        let dir = legacy_dir();
        let db = Database::open(dir.path(), TestClock::new()).unwrap();
        let saved = bootstrap_accounts(&db, &SessionStore::new(dir.path())).unwrap();
        assert_eq!(saved.len(), 1);
        assert_eq!(saved[0].steam_id, STEAM_ID);
        let accounts = db.list_accounts().unwrap();
        assert_eq!(accounts.len(), 1);
        assert_eq!(
            (&*accounts[0].steam_id, accounts[0].label),
            (STEAM_ID, None)
        );
        let key = SnapshotKey {
            steam_id: STEAM_ID,
            currency: "USD",
        };
        let snapshots = db.list_snapshots(key).unwrap();
        assert_eq!(snapshots.len(), 1);
        assert!((snapshots[0].total_value - 5.0).abs() < f64::EPSILON);
        let units = db.load_units(STEAM_ID).unwrap();
        assert_eq!((&*units[0].unit_id, units[0].item_count), ("42", 1));
        let key = format!("steam-login-cooldown-until:{STEAM_ID}");
        assert_eq!(db.cached_stale(&key).unwrap().as_deref(), Some(COOLDOWN));
    }

    #[test]
    fn running_the_upgrade_twice_changes_nothing() {
        let dir = legacy_dir();
        let db = Database::open(dir.path(), TestClock::new()).unwrap();
        let sessions = SessionStore::new(dir.path());
        bootstrap_accounts(&db, &sessions).unwrap();
        let label = Some(AccountLabel::Main);
        db.set_account_label(STEAM_ID, label).unwrap();
        bootstrap_accounts(&db, &sessions).unwrap();
        let accounts = db.list_accounts().unwrap();
        assert_eq!(accounts.len(), 1);
        assert_eq!(accounts[0].label, label);
    }
}

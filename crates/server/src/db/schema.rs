//! The tables, and the steps that bring an older database up to date.
//!
//! The text is the TypeScript's to the last space: SQLite stores it, and a database is meant to
//! look the same whichever version made it.

use rusqlite::Connection;

pub(super) const SCHEMA: &str = "
  PRAGMA journal_mode = WAL;
  PRAGMA synchronous = NORMAL;
  CREATE TABLE IF NOT EXISTS cache (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    fetched_at INTEGER NOT NULL
  );
  CREATE TABLE IF NOT EXISTS unit_contents (
    steam_id TEXT NOT NULL,
    unit_id TEXT NOT NULL,
    item_count INTEGER NOT NULL,
    items_json TEXT NOT NULL,
    loaded_at INTEGER NOT NULL,
    PRIMARY KEY (steam_id, unit_id)
  );
  CREATE TABLE IF NOT EXISTS value_snapshots (
    steam_id TEXT NOT NULL,
    currency TEXT NOT NULL,
    taken_at INTEGER NOT NULL,
    total_value REAL NOT NULL,
    inventory_value REAL NOT NULL,
    storage_value REAL NOT NULL,
    item_count INTEGER NOT NULL,
    PRIMARY KEY (steam_id, currency, taken_at)
  );
  CREATE TABLE IF NOT EXISTS history_events (
    steam_id TEXT NOT NULL,
    event_id TEXT NOT NULL,
    occurred_at INTEGER NOT NULL,
    event_json TEXT NOT NULL,
    PRIMARY KEY (steam_id, event_id)
  );
  CREATE TABLE IF NOT EXISTS history_sync (
    steam_id TEXT PRIMARY KEY,
    state_json TEXT NOT NULL
  );
  CREATE INDEX IF NOT EXISTS history_events_by_time
    ON history_events (steam_id, occurred_at DESC, event_id DESC);
  CREATE INDEX IF NOT EXISTS value_snapshots_by_time
    ON value_snapshots (taken_at);
";

/// Schema changes, applied in order and tracked by `PRAGMA user_version`. Never edit an entry
/// that has shipped; append a new one. Each runs inside a transaction.
const MIGRATIONS: [&str; 3] = [
    // Multi-account: every per-account table is already keyed by steam_id, so existing rows
    // belong to their account unchanged; this table only records which accounts are tracked.
    "CREATE TABLE IF NOT EXISTS accounts (
    steam_id TEXT PRIMARY KEY,
    label TEXT,
    added_at INTEGER NOT NULL
  )",
    // Free-text notes on items, keyed like the other per-account tables. Item ids are stable
    // asset ids, so a note survives every re-sync.
    "CREATE TABLE IF NOT EXISTS item_notes (
    steam_id TEXT NOT NULL,
    item_id TEXT NOT NULL,
    note TEXT NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (steam_id, item_id)
  )",
    // Global watchlist of market items, owned or not. The added_* columns record the price
    // when the item was added; all three are null when the feed had no price then.
    "CREATE TABLE IF NOT EXISTS watchlist (
    market_hash_name TEXT PRIMARY KEY,
    added_at INTEGER NOT NULL,
    added_price REAL NULL,
    added_currency TEXT NULL,
    added_marketplace TEXT NULL
  )",
];
const USER_VERSION: &str = "user_version";

/// Runs the migrations this database has not had. One from a newer version is left alone.
pub(super) fn migrate(connection: &mut Connection) -> rusqlite::Result<()> {
    let current: i64 = connection.pragma_query_value(None, USER_VERSION, |row| row.get(0))?;
    let pending = (1_i64..)
        .zip(MIGRATIONS)
        .filter(|(version, _)| *version > current);
    for (version, migration) in pending {
        let transaction = connection.transaction()?;
        transaction.execute_batch(migration)?;
        transaction.pragma_update(None, USER_VERSION, version)?;
        transaction.commit()?;
    }
    Ok(())
}

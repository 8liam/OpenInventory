-- Recorded from server/db/db.ts by scripts/parity/fixture-generate.ts.
CREATE TABLE cache (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL,
    fetched_at INTEGER NOT NULL
  );
CREATE TABLE unit_contents (
    steam_id TEXT NOT NULL,
    unit_id TEXT NOT NULL,
    item_count INTEGER NOT NULL,
    items_json TEXT NOT NULL,
    loaded_at INTEGER NOT NULL,
    PRIMARY KEY (steam_id, unit_id)
  );
CREATE TABLE value_snapshots (
    steam_id TEXT NOT NULL,
    currency TEXT NOT NULL,
    taken_at INTEGER NOT NULL,
    total_value REAL NOT NULL,
    inventory_value REAL NOT NULL,
    storage_value REAL NOT NULL,
    item_count INTEGER NOT NULL,
    PRIMARY KEY (steam_id, currency, taken_at)
  );
CREATE TABLE history_events (
    steam_id TEXT NOT NULL,
    event_id TEXT NOT NULL,
    occurred_at INTEGER NOT NULL,
    event_json TEXT NOT NULL,
    PRIMARY KEY (steam_id, event_id)
  );
CREATE TABLE history_sync (
    steam_id TEXT PRIMARY KEY,
    state_json TEXT NOT NULL
  );
CREATE INDEX history_events_by_time
    ON history_events (steam_id, occurred_at DESC, event_id DESC);
CREATE INDEX value_snapshots_by_time
    ON value_snapshots (taken_at);
CREATE TABLE accounts (
    steam_id TEXT PRIMARY KEY,
    label TEXT,
    added_at INTEGER NOT NULL
  );
CREATE TABLE item_notes (
    steam_id TEXT NOT NULL,
    item_id TEXT NOT NULL,
    note TEXT NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (steam_id, item_id)
  );
CREATE TABLE watchlist (
    market_hash_name TEXT PRIMARY KEY,
    added_at INTEGER NOT NULL,
    added_price REAL NULL,
    added_currency TEXT NULL,
    added_marketplace TEXT NULL
  );
PRAGMA user_version = 3;

import { existsSync, mkdirSync, renameSync } from "node:fs";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { SERVER_LIMITS } from "../server.config.ts";
import type { GcItem } from "../steam/steam.types.ts";
import type { HistoryEvent, HistorySyncState } from "../cases/cases.types.ts";
import { ACCOUNT_LABELS } from "../../src/lib/accounts/accounts.config.ts";
import type { Account, AccountLabel } from "../../src/lib/accounts/accounts.types.ts";
import type { Database, SnapshotKey, ValueSnapshot, WatchlistRow } from "./db.types.ts";

const DB_FILE = "openinventory.db";
const DB_SIDECARS = ["-wal", "-shm"] as const;
const QUICK_CHECK_OK = "ok";
const QUICK_CHECK_SQL = "PRAGMA quick_check(1)";
/** Primary SQLite result codes for a file that is malformed (SQLITE_CORRUPT) or not a database (SQLITE_NOTADB). */
const SQLITE_CORRUPT_CODES: readonly number[] = [11, 26];
/** Extended result codes (e.g. SQLITE_CORRUPT_INDEX) carry the primary code in their low byte. */
const SQLITE_PRIMARY_CODE_MASK = 0xff;
/** Opens that must fail as corrupt before the file is set aside, so a one-off misread can't move a healthy database. */
const CORRUPTION_CHECKS = 2;
const QUARANTINE_SUFFIX = ".corrupt-";
const DAY_MS = 86_400_000;
const BUFFER_TAG = "Buffer";
const DATE_KEYS: ReadonlySet<string> = new Set(["tradable_after"]);

const SCHEMA = `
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
`;

/**
 * Schema changes, applied in order and tracked by `PRAGMA user_version`. Never edit an
 * entry that has shipped; append a new one. Each runs inside a transaction.
 */
const MIGRATIONS: readonly string[] = [
  // Multi-account: every per-account table is already keyed by steam_id, so existing rows
  // belong to their account unchanged; this table only records which accounts are tracked.
  `CREATE TABLE IF NOT EXISTS accounts (
    steam_id TEXT PRIMARY KEY,
    label TEXT,
    added_at INTEGER NOT NULL
  )`,
  // Free-text notes on items, keyed like the other per-account tables. Item ids are stable
  // asset ids, so a note survives every re-sync.
  `CREATE TABLE IF NOT EXISTS item_notes (
    steam_id TEXT NOT NULL,
    item_id TEXT NOT NULL,
    note TEXT NOT NULL,
    updated_at INTEGER NOT NULL,
    PRIMARY KEY (steam_id, item_id)
  )`,
  // Global watchlist of market items, owned or not. The added_* columns record the price
  // when the item was added; all three are null when the feed had no price then.
  `CREATE TABLE IF NOT EXISTS watchlist (
    market_hash_name TEXT PRIMARY KEY,
    added_at INTEGER NOT NULL,
    added_price REAL NULL,
    added_currency TEXT NULL,
    added_marketplace TEXT NULL
  )`,
];
const USER_VERSION_SQL = "PRAGMA user_version";

function migrate(db: DatabaseSync): void {
  const row = db.prepare(USER_VERSION_SQL).get() as { user_version: number } | undefined;
  const current = row?.user_version ?? 0;
  for (let version = current; version < MIGRATIONS.length; version++) {
    db.exec("BEGIN");
    try {
      db.exec(MIGRATIONS[version] ?? "");
      db.exec(`${USER_VERSION_SQL} = ${version + 1}`);
      db.exec("COMMIT");
    } catch (error) {
      db.exec("ROLLBACK");
      throw error;
    }
  }
}

function isAccountLabel(value: unknown): value is AccountLabel {
  return ACCOUNT_LABELS.some((label) => label === value);
}

type BufferJson = { readonly type: typeof BUFFER_TAG; readonly data: readonly number[] };

function isBufferJson(value: unknown): value is BufferJson {
  return (
    typeof value === "object" &&
    value !== null &&
    (value as BufferJson).type === BUFFER_TAG &&
    Array.isArray((value as BufferJson).data)
  );
}

/** GC items carry Buffers and Dates; revive them after a JSON round-trip. */
function reviveItem(key: string, value: unknown): unknown {
  if (isBufferJson(value)) return Buffer.from(value.data);
  if (DATE_KEYS.has(key) && typeof value === "string") return new Date(value);
  return value;
}

type Row = Record<string, string | number | bigint | Uint8Array | null>;

class IntegrityError extends Error {}

function isCorruption(error: unknown): boolean {
  if (error instanceof IntegrityError) return true;
  const code = (error as { errcode?: unknown } | null)?.errcode;
  return typeof code === "number" && SQLITE_CORRUPT_CODES.includes(code & SQLITE_PRIMARY_CODE_MASK);
}

function openChecked(path: string): DatabaseSync {
  const db = new DatabaseSync(path);
  try {
    db.exec(SCHEMA);
    migrate(db);
    const verdict = Object.values(db.prepare(QUICK_CHECK_SQL).get() ?? {})[0];
    if (verdict !== QUICK_CHECK_OK)
      throw new IntegrityError(`integrity check failed: ${String(verdict)}`);
    return db;
  } catch (error) {
    db.close();
    throw error;
  }
}

/** Moves a damaged database (and its WAL files) aside so it can be inspected, never deleted. */
function quarantine(path: string): string {
  const stamp = new Date().toISOString().replace(/[:.]/g, "-");
  for (const suffix of ["", ...DB_SIDECARS]) {
    if (existsSync(path + suffix))
      renameSync(path + suffix, `${path}${suffix}${QUARANTINE_SUFFIX}${stamp}`);
  }
  return `${path}${QUARANTINE_SUFFIX}${stamp}`;
}

/**
 * Opens the database. A corrupt file would otherwise crash the server on every
 * start, so it is set aside and a fresh one created; everything in it is
 * re-fetchable from Steam except value history, which stays in the quarantined copy.
 * Only corruption does this: busy, locked, I/O and permission errors still throw.
 */
function openOrRecover(path: string): DatabaseSync {
  let corruption: unknown;
  for (let attempt = 0; attempt < CORRUPTION_CHECKS; attempt++) {
    try {
      return openChecked(path);
    } catch (error) {
      if (!isCorruption(error)) throw error;
      corruption = error;
    }
  }
  const moved = quarantine(path);
  console.error(
    `[db] database is corrupt (${String(corruption)}); moved to ${moved}, starting fresh`,
  );
  return openChecked(path);
}

export function openDatabase(dataDir: string): Database {
  mkdirSync(dataDir, { recursive: true });
  const db = openOrRecover(join(dataDir, DB_FILE));

  const getCache = db.prepare("SELECT value, fetched_at FROM cache WHERE key = ?");
  const putCache = db.prepare(
    "INSERT INTO cache (key, value, fetched_at) VALUES (?, ?, ?) ON CONFLICT(key) DO UPDATE SET value = excluded.value, fetched_at = excluded.fetched_at",
  );
  const rewriteCache = db.prepare("UPDATE cache SET value = ? WHERE key = ?");
  const putUnit = db.prepare(
    "INSERT INTO unit_contents (steam_id, unit_id, item_count, items_json, loaded_at) VALUES (?, ?, ?, ?, ?) ON CONFLICT(steam_id, unit_id) DO UPDATE SET item_count = excluded.item_count, items_json = excluded.items_json, loaded_at = excluded.loaded_at",
  );
  const getUnits = db.prepare(
    "SELECT unit_id, item_count, items_json FROM unit_contents WHERE steam_id = ?",
  );
  const listUnitIds = db.prepare("SELECT unit_id FROM unit_contents WHERE steam_id = ?");
  const deleteUnit = db.prepare("DELETE FROM unit_contents WHERE steam_id = ? AND unit_id = ?");
  const deleteUnits = db.prepare("DELETE FROM unit_contents WHERE steam_id = ?");
  const putSnapshot = db.prepare(
    "INSERT OR REPLACE INTO value_snapshots (steam_id, currency, taken_at, total_value, inventory_value, storage_value, item_count) VALUES (?, ?, ?, ?, ?, ?, ?)",
  );
  const lastSnapshot = db.prepare(
    "SELECT MAX(taken_at) AS taken_at FROM value_snapshots WHERE steam_id = ? AND currency = ?",
  );
  const listSnapshots = db.prepare(
    "SELECT taken_at, total_value, inventory_value, storage_value, item_count FROM value_snapshots WHERE steam_id = ? AND currency = ? ORDER BY taken_at",
  );
  const insertEvent = db.prepare(
    "INSERT OR IGNORE INTO history_events (steam_id, event_id, occurred_at, event_json) VALUES (?, ?, ?, ?)",
  );
  const listEvents = db.prepare(
    "SELECT event_json FROM history_events WHERE steam_id = ? ORDER BY occurred_at DESC, event_id DESC",
  );
  const hasEvent = db.prepare(
    "SELECT 1 AS present FROM history_events WHERE steam_id = ? AND event_id = ?",
  );
  const getSync = db.prepare("SELECT state_json FROM history_sync WHERE steam_id = ?");
  const putSync = db.prepare(
    "INSERT INTO history_sync (steam_id, state_json) VALUES (?, ?) ON CONFLICT(steam_id) DO UPDATE SET state_json = excluded.state_json",
  );
  const listAccounts = db.prepare(
    "SELECT steam_id, label, added_at FROM accounts ORDER BY added_at, rowid",
  );
  const insertAccount = db.prepare(
    "INSERT OR IGNORE INTO accounts (steam_id, label, added_at) VALUES (?, NULL, ?)",
  );
  const updateLabel = db.prepare("UPDATE accounts SET label = ? WHERE steam_id = ?");
  const deleteAccount = db.prepare("DELETE FROM accounts WHERE steam_id = ?");
  const listNotes = db.prepare("SELECT item_id, note FROM item_notes WHERE steam_id = ?");
  const putNote = db.prepare(
    "INSERT INTO item_notes (steam_id, item_id, note, updated_at) VALUES (?, ?, ?, ?) ON CONFLICT(steam_id, item_id) DO UPDATE SET note = excluded.note, updated_at = excluded.updated_at",
  );
  const deleteNote = db.prepare("DELETE FROM item_notes WHERE steam_id = ? AND item_id = ?");
  const listWatchlist = db.prepare(
    "SELECT market_hash_name, added_at, added_price, added_currency, added_marketplace FROM watchlist ORDER BY added_at, rowid",
  );
  const insertWatchlist = db.prepare(
    "INSERT OR IGNORE INTO watchlist (market_hash_name, added_at, added_price, added_currency, added_marketplace) VALUES (?, ?, ?, ?, ?)",
  );
  const deleteWatchlist = db.prepare("DELETE FROM watchlist WHERE market_hash_name = ?");
  const hasWatchlist = db.prepare("SELECT 1 AS present FROM watchlist WHERE market_hash_name = ?");
  const countWatchlist = db.prepare("SELECT COUNT(*) AS total FROM watchlist");
  let historyVersion = 0;
  /** Runs `work` atomically: committed on return, rolled back if it throws. */
  const transaction = <T>(work: () => T): T => {
    db.exec("BEGIN");
    try {
      const result = work();
      db.exec("COMMIT");
      return result;
    } catch (error) {
      db.exec("ROLLBACK");
      throw error;
    }
  };
  const pruneSnapshots = db.prepare("DELETE FROM value_snapshots WHERE taken_at < ?");

  return {
    getCache(key, maxAgeMs) {
      const row = getCache.get(key) as Row | undefined;
      if (!row || Date.now() - Number(row.fetched_at) > maxAgeMs) return undefined;
      return String(row.value);
    },
    getCacheStale(key) {
      const row = getCache.get(key) as Row | undefined;
      return row ? String(row.value) : undefined;
    },
    setCache(key, value) {
      putCache.run(key, value, Date.now());
    },
    replaceCacheValue(key, value) {
      rewriteCache.run(value, key);
    },
    saveUnit(steamId, unitId, itemCount, items) {
      putUnit.run(steamId, unitId, itemCount, JSON.stringify(items), Date.now());
    },
    loadUnits(steamId) {
      const units = new Map<string, { itemCount: number; items: readonly GcItem[] }>();
      for (const row of getUnits.all(steamId) as Row[]) {
        units.set(String(row.unit_id), {
          itemCount: Number(row.item_count),
          items: JSON.parse(String(row.items_json), reviveItem) as GcItem[],
        });
      }
      return units;
    },
    pruneUnits(steamId, keepIds) {
      const keep = new Set(keepIds);
      for (const row of listUnitIds.all(steamId) as Row[]) {
        if (!keep.has(String(row.unit_id))) deleteUnit.run(steamId, String(row.unit_id));
      }
    },
    clearUnits(steamId) {
      deleteUnits.run(steamId);
    },
    addSnapshot({ steamId, currency }: SnapshotKey, s: ValueSnapshot) {
      putSnapshot.run(
        steamId,
        currency,
        s.takenAt,
        s.totalValue,
        s.inventoryValue,
        s.storageValue,
        s.itemCount,
      );
      pruneSnapshots.run(Date.now() - SERVER_LIMITS.snapshotRetentionDays * DAY_MS);
    },
    lastSnapshotAt({ steamId, currency }) {
      const row = lastSnapshot.get(steamId, currency) as Row | undefined;
      return row?.taken_at == null ? undefined : Number(row.taken_at);
    },
    listSnapshots({ steamId, currency }) {
      return (listSnapshots.all(steamId, currency) as Row[]).map((row) => ({
        takenAt: Number(row.taken_at),
        totalValue: Number(row.total_value),
        inventoryValue: Number(row.inventory_value),
        storageValue: Number(row.storage_value),
        itemCount: Number(row.item_count),
      }));
    },
    saveHistoryEvents(steamId, events) {
      const added = transaction(() => {
        let count = 0;
        for (const event of events) {
          const result = insertEvent.run(
            steamId,
            event.id,
            event.occurredAt,
            JSON.stringify(event),
          );
          count += Number(result.changes);
        }
        return count;
      });
      if (added > 0) historyVersion += 1;
      return added;
    },
    historyVersion: () => historyVersion,
    hasHistoryEvent(steamId, eventId) {
      return hasEvent.get(steamId, eventId) !== undefined;
    },
    loadHistoryEvents(steamId) {
      return (listEvents.all(steamId) as Row[]).map(
        (row) => JSON.parse(String(row.event_json)) as HistoryEvent,
      );
    },
    loadHistorySync(steamId) {
      const row = getSync.get(steamId) as Row | undefined;
      return row ? (JSON.parse(String(row.state_json)) as HistorySyncState) : undefined;
    },
    saveHistorySync(steamId, state) {
      putSync.run(steamId, JSON.stringify(state));
    },
    listAccounts: () =>
      (listAccounts.all() as Row[]).map((row): Account => ({
        steamId: String(row.steam_id),
        label: isAccountLabel(row.label) ? row.label : null,
        addedAt: Number(row.added_at),
      })),
    addAccount(steamId) {
      insertAccount.run(steamId, Date.now());
    },
    setAccountLabel(steamId, label) {
      return Number(updateLabel.run(label, steamId).changes) > 0;
    },
    removeAccount(steamId) {
      deleteAccount.run(steamId);
    },
    loadItemNotes: (steamId) =>
      new Map(
        (listNotes.all(steamId) as Row[]).map((row) => [String(row.item_id), String(row.note)]),
      ),
    setItemNote(steamId, itemId, note) {
      if (note === null) deleteNote.run(steamId, itemId);
      else putNote.run(steamId, itemId, note, Date.now());
    },
    listWatchlist: () =>
      (listWatchlist.all() as Row[]).map((row): WatchlistRow => ({
        marketHashName: String(row.market_hash_name),
        addedAt: Number(row.added_at),
        addedPrice:
          row.added_price === null || row.added_currency === null || row.added_marketplace === null
            ? null
            : {
                price: Number(row.added_price),
                currency: String(row.added_currency),
                marketplace: String(row.added_marketplace),
              },
      })),
    hasWatchlistEntry: (marketHashName) => hasWatchlist.get(marketHashName) !== undefined,
    addWatchlistEntry(marketHashName, addedPrice) {
      const result = insertWatchlist.run(
        marketHashName,
        Date.now(),
        addedPrice?.price ?? null,
        addedPrice?.currency ?? null,
        addedPrice?.marketplace ?? null,
      );
      return Number(result.changes) > 0;
    },
    removeWatchlistEntry(marketHashName) {
      deleteWatchlist.run(marketHashName);
    },
    countWatchlist() {
      const row = countWatchlist.get() as Row | undefined;
      return Number(row?.total ?? 0);
    },
    close: () => db.close(),
  };
}

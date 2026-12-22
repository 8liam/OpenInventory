/** A database file written by the Node store, as SQL, and what Node reads back out of it. */
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync, type SQLOutputValue } from "node:sqlite";
import { openDatabase } from "../../server/db/db.ts";
import type { Database } from "../../server/db/db.types.ts";
import type { HistoryEvent } from "../../server/cases/cases.types.ts";
import { realItems } from "./server-items.ts";
import { fixtureAccounts, NOW } from "./server-setup.ts";

const DB_FILE = "openinventory.db";
const HOUR_MS = 3_600_000;
const FLOATS = [0.1 + 0.2, 1e21, 12, 1e-7] as const;

const EVENTS: readonly HistoryEvent[] = [1, 2].map((day) => ({
  id: `history${day}`,
  occurredAt: NOW - day * 24 * HOUR_MS,
  description: "Unlocked a container 🎁",
  lost: [],
  gained: [
    {
      name: "★ Karambit | Doppler",
      icon: null,
      color: "8650AC",
      type: "CSGO_Type_Knife",
      wear: "Factory New",
      statTrak: false,
      collection: null,
    },
  ],
}));

function fill(db: Database): void {
  const [main, trade] = fixtureAccounts();
  if (!main || !trade) throw new Error("The fixture has no accounts");
  db.setCache("prices:v2:USD:steam", JSON.stringify({ fetchedAt: NOW, entries: [] }));
  db.addAccount(main.steamId);
  db.addAccount(trade.steamId);
  db.setAccountLabel(trade.steamId, "trade");
  const items = realItems();
  db.saveUnit(main.steamId, "40000000001", items.length, items);
  db.saveUnit(main.steamId, "40000000002", 1000, items.slice(0, 2));
  db.saveUnit(trade.steamId, "40000000011", 0, []);
  db.setItemNote(main.steamId, "41000000119", "Blue gem\nit's not for sale; 'really' 💎");
  for (const [index, value] of FLOATS.entries())
    db.addSnapshot(
      { steamId: main.steamId, currency: "USD:buff163" },
      {
        takenAt: NOW - index * HOUR_MS,
        totalValue: value,
        inventoryValue: value,
        storageValue: 0,
        itemCount: index,
      },
    );
  db.saveHistoryEvents(main.steamId, EVENTS);
  db.saveHistorySync(main.steamId, {
    complete: false,
    resumeFrom: { time: 1_790_000_000, timeFrac: 7, s: "123" },
    updatedAt: NOW,
  });
  db.saveHistorySync(trade.steamId, { complete: true, resumeFrom: undefined, updatedAt: NOW });
  const paid = { price: 19.5, currency: "USD", marketplace: "buff163" };
  db.addWatchlistEntry("AK-47 | Redline (Field-Tested)", paid);
  db.addWatchlistEntry("★ Karambit | Doppler (Factory New)", null);
}

export function readBack(db: Database): unknown {
  return {
    accounts: db.listAccounts().map((account) => ({
      account,
      units: [...db.loadUnits(account.steamId)].map(([id, unit]) => ({ id, ...unit })),
      notes: Object.fromEntries(db.loadItemNotes(account.steamId)),
      snapshots: db.listSnapshots({ steamId: account.steamId, currency: "USD:buff163" }),
      events: db.loadHistoryEvents(account.steamId),
      sync: db.loadHistorySync(account.steamId) ?? null,
    })),
    prices: db.getCacheStale("prices:v2:USD:steam"),
    watchlist: db.listWatchlist(),
  };
}

function literal(value: SQLOutputValue): string {
  if (value === null) return "NULL";
  // SQLite reads 12 as an integer unless told otherwise; the column's type converts it back.
  return typeof value === "string" ? `'${value.replaceAll("'", "''")}'` : String(value);
}

function dump(file: string): string {
  const db = new DatabaseSync(file, { readOnly: true });
  const list = (sql: string) => db.prepare(sql).all();
  const version = Number(db.prepare("PRAGMA user_version").get()?.["user_version"]);
  const objects = list(
    "SELECT type, name, sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY rowid",
  );
  const inserts = objects
    .filter(({ type }) => type === "table")
    .flatMap(({ name }) =>
      list(`SELECT * FROM ${String(name)} ORDER BY rowid`).map(
        (row) =>
          `INSERT INTO ${String(name)} VALUES (${Object.values(row).map(literal).join(", ")});`,
      ),
    );
  return [
    "-- Written by server/db/db.ts, dumped by scripts/goldens/record-server.ts.",
    "PRAGMA journal_mode = WAL;",
    ...objects.map(({ sql }) => `${String(sql)};`),
    `PRAGMA user_version = ${version};`,
    "BEGIN;",
    ...inserts,
    "COMMIT;",
    "",
  ].join("\n");
}

export function recordDatabase(): { readonly sql: string; readonly contents: unknown } {
  const dir = mkdtempSync(join(tmpdir(), "openinventory-goldens-"));
  const db = openDatabase(dir);
  fill(db);
  const contents = readBack(db);
  db.close();
  return { sql: dump(join(dir, DB_FILE)), contents };
}

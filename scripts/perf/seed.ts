/** Writes a benchmark data dir: catalog rows copied from an existing database, made-up prices and history. */
import { rm } from "node:fs/promises";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { DEFAULT_MARKETPLACE } from "../../src/lib/settings/settings.config.ts";
import { ITEM_DATA, PRICE_DATA } from "../../src/lib/storage/storage.config.ts";
import { openDatabase } from "../../server/db/db.ts";
import { project } from "../../server/items/catalog-project.ts";
import { CATALOG_FIELDS } from "../../server/items/catalog.config.ts";
import { PERF } from "./perf.config.ts";

const HOUR_MS = 3_600_000;
const PRICE_SPREAD = 500;

export async function seedDataDir(
  dataDir: string,
  catalogDb: string,
  /** Store catalog rows as the current app caches them after its next fetch. */
  slimCatalog = false,
): Promise<void> {
  await rm(dataDir, { recursive: true, force: true });
  openDatabase(dataDir).close();
  const db = new DatabaseSync(join(dataDir, "openinventory.db"));
  const now = Date.now();
  db.prepare("ATTACH DATABASE ? AS source").run(catalogDb);
  db.prepare("INSERT INTO cache SELECT key, value, ? FROM source.cache WHERE key LIKE ?").run(
    now,
    `${ITEM_DATA.cachePrefix}%`,
  );
  db.exec("DETACH DATABASE source");
  if (slimCatalog) {
    const update = db.prepare("UPDATE cache SET value = ? WHERE key = ?");
    for (const row of db.prepare("SELECT key, value FROM cache").all() as {
      key: string;
      value: string;
    }[])
      update.run(JSON.stringify(project(JSON.parse(row.value), CATALOG_FIELDS)), row.key);
    db.exec("VACUUM");
  }

  const names = new Set<string>();
  for (const row of db.prepare("SELECT value FROM cache").all() as { value: string }[])
    for (const record of JSON.parse(row.value) as { market_hash_name?: string }[])
      if (record.market_hash_name) names.add(record.market_hash_name);
  const entries = [...names].map((name, i) => [name, { price: 1 + ((i * 37) % PRICE_SPREAD) / 7 }]);
  const put = db.prepare("INSERT INTO cache (key, value, fetched_at) VALUES (?, ?, ?)");
  for (const marketplace of new Set([DEFAULT_MARKETPLACE, "skinport"]))
    put.run(
      `${PRICE_DATA.cachePrefix}${PERF.currency}:${marketplace}`,
      JSON.stringify({ fetchedAt: now, entries }),
      now,
    );

  const snapshot = db.prepare("INSERT INTO value_snapshots VALUES (?, ?, ?, ?, ?, ?, ?)");
  const currency = `${PERF.currency}:${DEFAULT_MARKETPLACE}`;
  db.exec("BEGIN");
  for (let hour = PERF.snapshotHours; hour > 0; hour--)
    snapshot.run(
      PERF.account.steamId,
      currency,
      now - hour * HOUR_MS,
      1000 + hour,
      400,
      600 + hour,
      3000,
    );
  const watch = db.prepare("INSERT INTO watchlist VALUES (?, ?, NULL, NULL, NULL)");
  for (const name of [...names].slice(0, PERF.watchlistEntries)) watch.run(name, now);
  db.exec("COMMIT");
  db.close();
}

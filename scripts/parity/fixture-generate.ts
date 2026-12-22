/**
 * Writes the offline half of the fixture: `gateway.json`, `seed.sql`, `schema.sql` and
 * `price-books/`. No network and no clock, so running it twice changes nothing.
 *
 *   node scripts/parity/fixture-generate.ts
 *
 * The schema and the stored price books come out of the TypeScript server's own code, so they are
 * references too: a Rust server has to accept both as they are.
 */
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
import { openDatabase } from "../../server/db/db.ts";
import {
  CATALOG_FIELDS_KEY_PREFIX,
  CATALOG_FIELDS_SIGNATURE,
} from "../../server/items/catalog.config.ts";
import { getPriceBook } from "../../server/prices/prices.ts";
import type { HistoryEvent, HistoryItem } from "../../server/cases/cases.types.ts";
import type { Marketplace } from "../../src/lib/settings/settings.types.ts";
import { FIXTURE_ACCOUNTS, FIXTURE_NOTES } from "./fixture-items.ts";
import { CATALOG_FILES } from "./fixture-upstream.config.ts";
import { ACCOUNTS, CLOCK_MS, DB_FILE, PATHS, PRICE_KEY_PREFIX } from "./parity.config.ts";

const MINUTE_MS = 60_000;
const HOUR_MS = 60 * MINUTE_MS;
const DAY_MS = 24 * HOUR_MS;
const STORED_BOOKS: readonly (readonly [string, Marketplace])[] = [
  ["USD", "buff163"],
  ["USD", "skinport"],
  ["EUR", "csfloat"],
];

type SqlValue = string | number | null;
const literal = (value: SqlValue) =>
  value === null
    ? "NULL"
    : typeof value === "number"
      ? String(value)
      : `'${value.replaceAll("'", "''")}'`;
const insert = (table: string, rows: readonly (readonly SqlValue[])[]) =>
  rows.map((row) => `INSERT INTO ${table} VALUES (${row.map(literal).join(", ")});`);

// --- Value history: hourly for two days, daily for a year, one gap, and a dip.
function snapshots(steamId: string, currency: string, base: number): SqlValue[][] {
  const ages = [
    ...Array.from({ length: 120 }, (_, i) => (120 - i) * 3 * DAY_MS).filter(
      (age) => age > 2 * DAY_MS,
    ),
    ...Array.from({ length: 48 }, (_, i) => (48 - i) * HOUR_MS),
    0,
  ];
  return ages
    .filter((age) => age < 60 * DAY_MS || age > 75 * DAY_MS)
    .map((age, index) => {
      const wave = Math.round(Math.sin(index / 7) * base * 8) / 100;
      const inventory = base + index * 3.25 + wave;
      const storage = Math.round(base * 0.3 * 100) / 100;
      return [
        steamId,
        currency,
        CLOCK_MS - age,
        Math.round((inventory + storage) * 100) / 100,
        Math.round(inventory * 100) / 100,
        storage,
        80 + (index % 9),
      ];
    });
}

// --- Inventory history: every event kind, golds, StatTrak and an unknown rarity.
const COLOR = {
  covert: "eb4b4b",
  classified: "d32ce6",
  restricted: "8847ff",
  milSpec: "4b69ff",
} as const;
const item = (
  name: string,
  color: string | null,
  type: string | null,
  extra: Partial<HistoryItem> = {},
): HistoryItem => ({
  name,
  icon: `parity-${name.length}`,
  color,
  type,
  wear: null,
  statTrak: name.startsWith("StatTrak™"),
  collection: null,
  ...extra,
});
const RIFLE = "CSGO_Type_Rifle";
const KNIFE = "CSGO_Type_Knife";
const crate = (name: string) => item(name, "b0c3d9", "CSGO_Type_WeaponCase");
const key = item("Chroma 2 Case Key", "b0c3d9", "CSGO_Tool_WeaponCase_KeyTag");
const DROPS: readonly HistoryItem[] = [
  item("AK-47 | Elite Build", COLOR.milSpec, RIFLE, { wear: "Field-Tested" }),
  item("MP7 | Armor Core", COLOR.milSpec, "CSGO_Type_SMG", { wear: "Minimal Wear" }),
  item("AK-47 | Elite Build", COLOR.milSpec, RIFLE, { wear: "Well-Worn" }),
  item("AWP | Worm God", COLOR.restricted, "CSGO_Type_SniperRifle"),
  item("StatTrak™ P250 | Valence", COLOR.milSpec, "CSGO_Type_Pistol"),
  item("Galil AR | Eco", COLOR.classified, RIFLE),
  item("Sawed-Off | Origami", COLOR.milSpec, "CSGO_Type_Shotgun"),
  item("M4A1-S | Hyper Beast", COLOR.covert, RIFLE),
];
const unlocked = "Unlocked a container";
let sequence = 0;
const event = (
  ageHours: number,
  description: string,
  lost: readonly HistoryItem[],
  gained: readonly HistoryItem[],
): HistoryEvent => {
  sequence += 1;
  return {
    id: `parity-${String(sequence).padStart(4, "0")}`,
    occurredAt: CLOCK_MS - ageHours * HOUR_MS,
    description,
    lost,
    gained,
  };
};
const events: readonly HistoryEvent[] = [
  ...Array.from({ length: 46 }, (_, i) =>
    event(
      20 + i * 77,
      unlocked,
      [crate(i % 5 === 0 ? "Clutch Case" : "Chroma 2 Case"), key],
      [
        i === 9
          ? item("★ Karambit | Doppler", "8650ac", KNIFE)
          : i === 31
            ? item("★ StatTrak™ Bayonet | Marble Fade", COLOR.covert, KNIFE, { statTrak: true })
            : i === 4
              ? item("AWP | Unknown Finish", null, "CSGO_Type_SniperRifle", { icon: null })
              : (DROPS[(i * 5) % DROPS.length] as HistoryItem),
      ],
    ),
  ),
  // The same minute twice, so only the event id orders them.
  event(20, unlocked, [crate("Chroma 2 Case"), key], [DROPS[5] as HistoryItem]),
  ...[60, 900].map((age) =>
    event(
      age,
      unlocked,
      [crate("ESL One Cologne 2014 Cobblestone Souvenir Package")],
      [item("Souvenir MAC-10 | Indigo", "b0c3d9", "CSGO_Type_SMG")],
    ),
  ),
  ...[33, 70, 400].map((age) =>
    event(
      age,
      unlocked,
      [crate("EMS Katowice 2014 Legends")],
      [item("Sticker | Titan | Katowice 2014", COLOR.milSpec, "CSGO_Tool_Sticker")],
    ),
  ),
  event(
    200,
    "Crafted",
    Array.from({ length: 10 }, () => DROPS[0] as HistoryItem),
    [item("AWP | Worm God", COLOR.restricted, "CSGO_Type_SniperRifle")],
  ),
  event(
    220,
    "Crafted",
    Array.from({ length: 5 }, () => DROPS[7] as HistoryItem),
    [item("★ Karambit | Fade", "8650ac", KNIFE)],
  ),
  event(48, "Earned a new rank and got a drop", [], [crate("Chroma 2 Case")]),
  event(650, "Got an item drop", [], [item("P90 | Storm", "b0c3d9", "CSGO_Type_SMG")]),
  // Kinds the page leaves out.
  event(90, "Traded with", [DROPS[3] as HistoryItem], []),
  event(95, unlocked, [crate("Anubis Collection Package")], [DROPS[1] as HistoryItem]),
];

const watchlist: SqlValue[][] = [
  ["AK-47 | Redline (Field-Tested)", CLOCK_MS - 90 * DAY_MS, 19.5, "USD", "buff163"],
  ["★ Karambit | Doppler (Factory New)", CLOCK_MS - 60 * DAY_MS, 1500, "USD", "buff163"],
  ["AWP | Asiimov (Field-Tested)", CLOCK_MS - 30 * DAY_MS, 101.25, "EUR", "csfloat"],
  ["M4A4 | Howl (Factory New)", CLOCK_MS - 20 * DAY_MS, null, null, null],
  // In the catalog, but in no price feed.
  ["Sticker | Headhunter (Foil)", CLOCK_MS - 10 * DAY_MS, 3.1, "USD", "buff163"],
  [
    "★ Specialist Gloves | Chocolate Chesterfield (Battle-Scarred)",
    CLOCK_MS - 5 * DAY_MS,
    80,
    "USD",
    "buff163",
  ],
  // No longer in the catalog at all.
  ["Sticker | Removed From The Game", CLOCK_MS - 4 * DAY_MS, 1, "USD", "buff163"],
  ["Chroma 2 Case", CLOCK_MS - DAY_MS, 2.5, "USD", "skinport"],
];

const work = await mkdtemp(join(tmpdir(), "oi-parity-generate-"));
try {
  await mkdir(PATHS.priceBooks, { recursive: true });
  const feedOf = async (url: string) =>
    readFile(join(PATHS.feeds, url.split("/").at(-1) ?? ""), "utf8");
  globalThis.fetch = async (input) =>
    new Response(await feedOf(input instanceof Request ? input.url : input.toString()));
  Date.now = () => CLOCK_MS;
  const db = openDatabase(work);
  for (const [currency, marketplace] of STORED_BOOKS) {
    await getPriceBook(db, currency, marketplace);
    const stored = db.getCacheStale(`${PRICE_KEY_PREFIX}${currency}:${marketplace}`) ?? "";
    await writeFile(join(PATHS.priceBooks, `${currency}-${marketplace}.json`), stored);
  }
  db.close();

  const raw = new DatabaseSync(join(work, DB_FILE));
  const objects = raw
    .prepare("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL ORDER BY rowid")
    .all() as { sql: string }[];
  const { user_version: version } = raw.prepare("PRAGMA user_version").get() as {
    user_version: number;
  };
  raw.close();
  await writeFile(
    PATHS.schema,
    `-- Recorded from server/db/db.ts by scripts/parity/fixture-generate.ts.\n${objects
      .map(({ sql }) => `${sql};`)
      .join("\n")}\nPRAGMA user_version = ${version};\n`,
  );
} finally {
  await rm(work, { recursive: true, force: true });
}

const { main, trade } = ACCOUNTS;
const seed = [
  "-- Written by scripts/parity/fixture-generate.ts. Apply after schema.sql.",
  "BEGIN;",
  ...insert(
    "cache",
    [
      ["pref:price-scopes", JSON.stringify(["USD:buff163"])] as const,
      ...CATALOG_FILES.map(
        (file) => [`${CATALOG_FIELDS_KEY_PREFIX}${file}`, CATALOG_FIELDS_SIGNATURE] as const,
      ),
    ].map(([name, value]) => [name, value, CLOCK_MS]),
  ),
  ...insert("accounts", [
    [main, "main", CLOCK_MS - 400 * DAY_MS],
    [trade, "trade", CLOCK_MS - 200 * DAY_MS],
  ]),
  ...insert(
    "item_notes",
    FIXTURE_NOTES.map(([account, id, note]) => [account, id, note, CLOCK_MS - DAY_MS]),
  ),
  ...insert("watchlist", watchlist),
  ...insert("value_snapshots", [
    ...snapshots(main, "USD:buff163", 236_000),
    // Skinport keeps the key that rows had before marketplaces existed.
    ...snapshots(main, "USD", 53_640.5).slice(-60),
    ...snapshots(trade, "USD:buff163", 6_400.75).slice(20),
  ]),
  ...insert(
    "history_events",
    events.map((entry) => [main, entry.id, entry.occurredAt, JSON.stringify(entry)]),
  ),
  ...insert("history_sync", [
    [main, JSON.stringify({ complete: true, updatedAt: CLOCK_MS - 5 * MINUTE_MS })],
  ]),
  "COMMIT;",
];
await writeFile(PATHS.seed, `${seed.join("\n")}\n`);

const rows = (values: readonly unknown[], indent: string) =>
  values.length === 0
    ? "[]"
    : `[\n${values.map((value) => `${indent}  ${JSON.stringify(value)}`).join(",\n")}\n${indent}]`;
const accounts = Object.entries(FIXTURE_ACCOUNTS).map(
  ([steamId, account]) => `  ${JSON.stringify(steamId)}: {
    "session": ${JSON.stringify(account.session)},
    "inventory": ${rows(account.inventory, "    ")},
    "units": ${rows(account.units, "    ")},
    "offers": ${JSON.stringify(account.offers)}
  }`,
);
await writeFile(PATHS.gateway, `{\n${accounts.join(",\n")}\n}\n`);

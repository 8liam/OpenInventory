/**
 * Records what the pure TypeScript functions return for awkward input, for
 * `crates/core/tests/logic.rs`.
 *
 *   node --import ./fixtures/golden/core/register.ts fixtures/golden/core/record-logic.ts
 */
import { readFileSync, writeFileSync } from "node:fs";
import { compareToOdds } from "../../../src/lib/cases/odds-luck.ts";
import type { HistoryPoint } from "../../../src/lib/items/dashboard.types.ts";
import {
  historyToCsv,
  historyToJson,
  itemsToCsv,
  itemsToJson,
} from "../../../src/lib/items/export-csv.ts";
import { matchesItem } from "../../../src/lib/items/item-search.ts";
import type { InventoryResponse, ItemView } from "../../../src/lib/items/item.types.ts";
import { PATTERN_TIERS } from "../../../src/lib/items/patterns/pattern-tiers.config.ts";
import { resolvePatternTier } from "../../../src/lib/items/patterns/pattern-tiers.ts";
import { INVENTORY_LOCATION_ID } from "../../../src/lib/items/item.types.ts";
import { CONDITION_KINDS } from "../../../src/lib/organiser/organiser.config.ts";
import { computePlan } from "../../../src/lib/organiser/organiser.plan.ts";
import { rulesSchema, type PlanInput } from "../../../src/lib/organiser/organiser.types.ts";
import { parseStoredSettings } from "../../../src/lib/settings/settings.parse.ts";
import { monotonePath, type PlotPoint } from "../../../src/utils/smooth-path.ts";
import { makeItem } from "../../../test/fixtures.ts";

/** One JSON value per line, so a changed case is a changed line. */
const out = (name: string, cases: readonly unknown[]) =>
  writeFileSync(
    new URL(`./logic/${name}.jsonl`, import.meta.url),
    cases.map((entry) => `${JSON.stringify(entry)}\n`).join(""),
  );

/** The same small generator on every run, so a re-recording only changes when the code does. */
function seeded(seed: number): (below: number) => number {
  let state = seed;
  return (below) => {
    state = (state * 1_664_525 + 1_013_904_223) >>> 0;
    // The low bits of this kind of generator repeat quickly.
    return (state >>> 12) % below;
  };
}

const recorded = JSON.parse(
  readFileSync(new URL("./wire/server.json", import.meta.url), "utf8"),
) as { readonly inventory: string };
const { items: serverItems } = JSON.parse(recorded.inventory) as InventoryResponse;
const sticker = (name: string) => ({ name, imageUrl: null, marketHashName: null, price: null });
const charm = (name: string) => ({ ...sticker(name), pattern: 7, videoUrl: null });
const TRICKY_NAMES = [
  "+1",
  "-1",
  "@SUM(A1)",
  "\t=cmd",
  "\uFEFF=1",
  "\u00A0-1",
  "\u0085=1",
  '"quoted", and\r\nbroken',
  "",
  "İstanbul ΑΣ ß 😀",
];
const WEARS = [0, 1, 0.1 + 0.2, 0.000001, 1e-7, 0.07000000029802322, null];
const items: readonly ItemView[] = [
  ...serverItems,
  ...TRICKY_NAMES.map((name, i) =>
    makeItem({
      id: String(i),
      name,
      customName: name,
      note: i % 2 === 0 ? name : null,
      wear: WEARS[i % WEARS.length] ?? null,
      price: i % 3 === 0 ? null : 10 ** (i * 3 - 6) * 1.5,
      stickers: [sticker("A"), sticker(name)],
      charms: [charm("Little ΣΑΣ")],
      pattern: i,
      isStatTrak: true,
    }),
  ),
];
const TIMES = [0, -1, 951_782_400_000, 1_799_999_999_999, -62_198_755_200_000, 253_402_300_800_000];
const history: readonly HistoryPoint[] = TIMES.map((takenAt, i) => ({
  takenAt,
  totalValue: 100 / (i + 3),
  inventoryValue: i * 1e21,
  storageValue: i * -0.0000015,
}));
out("export", [
  {
    items,
    history,
    itemsCsv: itemsToCsv(items, "USD"),
    itemsJson: itemsToJson(items, "USD"),
    historyCsv: historyToCsv(history, "EUR"),
    historyJson: historyToJson(history, "EUR"),
    emptyJson: itemsToJson([], "USD"),
  },
]);

const QUERIES = [
  "",
  "  \uFEFF ",
  "\u0085",
  " İSTANBUL",
  "istanbul",
  "ας",
  "ΑΣ",
  "SS",
  "ß",
  "σασ",
  "little σας",
  "😀",
  "alpha collection",
  "howl",
  "ÜBERLAUF",
  '"ünïcode"',
  "76561198000000000:inventory:1",
  "76561198000000000:unit-1:100",
  "trade",
];
out(
  "search",
  QUERIES.map((query) => ({
    query,
    hits: items.flatMap((item, i) => (matchesItem(item, query) ? [i] : [])),
    account: matchesItem(makeItem(), query, "Boss · Trade ΑΣ"),
  })),
);

const SEED_COUNT = 1001;
const finishes = new Map<string, Set<number>>();
for (const { weapon, finish, groups } of PATTERN_TIERS.tables)
  finishes.set(
    `${weapon} | ${finish}`,
    new Set(groups.flatMap((group) => group.paintIndexes ?? [])),
  );
for (const { weapon, finish, phases } of PATTERN_TIERS.phaseTables) {
  const kits = finishes.get(`${weapon} | ${finish}`) ?? new Set();
  for (const phase of phases) kits.add(phase.paintIndex);
  finishes.set(`${weapon} | ${finish}`, kits);
}
out(
  "patterns",
  [...finishes].flatMap(([name, kits]) =>
    [null, ...kits].map((paintIndex) => {
      const matches = Array.from({ length: SEED_COUNT }, (_, paintSeed) =>
        resolvePatternTier({ name: `★ StatTrak™ ${name}`, paintSeed, paintIndex }),
      );
      return {
        name,
        paintIndex,
        /** One digit per seed: its tier, or 0 for none. */
        tiers: matches.map((match) => match?.tier ?? 0).join(""),
        kinds: [
          ...new Set(
            matches.flatMap((match) =>
              match ? [`${match.group}/${match.label}/${match.tierCount}`] : [],
            ),
          ),
        ],
      };
    }),
  ),
);

const random = seeded(7);
const paths: readonly (readonly PlotPoint[])[] = [
  [],
  [{ x: 0.1 + 0.2, y: -4 }],
  [
    { x: 0.25, y: -0.25 },
    { x: 0.35, y: -0.04 },
    { x: 0.75, y: 0.05 },
  ],
  ...Array.from({ length: 30 }, (_, i) =>
    Array.from({ length: 2 + i }, (__, x) => ({
      x: (x * 700) / (1 + i),
      y: random(4) === 0 ? 50 : random(100_000) / (i % 2 === 0 ? 400 : 7),
    })),
  ),
];
out(
  "paths",
  paths.map((points) => ({ points, path: monotonePath(points) })),
);

const ODDS = [79.923, 15.985, 3.197, 0.639, 0.256, 50, 100, 0];
out(
  "odds",
  ODDS.flatMap((odds) =>
    [
      [0, 0],
      [1, 412],
      [3, 1000],
      [900, 1000],
      [7, 9973],
    ].map(([count = 0, total = 0]) => ({
      count,
      total,
      odds,
      ...compareToOdds(count, total, odds),
    })),
  ),
);

const NAMES = ["Alpha Case", "ÉCLAIR  ", "Beta", "gamma case"];
const plans = Array.from({ length: 60 }, (_, round) => {
  const pick = seeded(round + 1);
  const unitCount = 1 + pick(5);
  const units = Array.from({ length: unitCount }, (__, i) => ({
    id: `u${i}`,
    name: `Unit ${i}`,
    itemCount: 1000 - (pick(3) === 0 ? pick(9) : 0),
    loaded: pick(25) !== 0,
  }));
  const place = () => (pick(3) === 0 ? INVENTORY_LOCATION_ID : `u${pick(unitCount)}`);
  const items = Array.from({ length: pick(40) }, (__, i) => ({
    id: String(i),
    name: NAMES[pick(4)] ?? "",
    marketHashName: pick(2) === 0 ? null : (NAMES[pick(4)] ?? null),
    customName: pick(3) === 0 ? "My case" : null,
    category: pick(2) === 0 ? "Container" : "Rifle",
    rarityName: pick(3) === 0 ? null : "Classified",
    collections: pick(2) === 0 ? [] : ["The Alpha Collection", "éclair"],
    locationId: place(),
  }));
  const values = {
    category: ["container", " RIFLE "],
    rarity: ["classified", "covert"],
    collection: ["ÉCLAIR", "the alpha collection"],
    name: ["case", "éclair", "a"],
  } as const;
  const rules = Array.from({ length: 1 + pick(6) }, (__, i) => ({
    id: `r${pick(12) === 0 ? 0 : i}`,
    targetUnitId: pick(20) === 0 ? "gone" : `u${pick(unitCount)}`,
    conditions: Array.from({ length: 1 + pick(2) }, () => {
      const kind = CONDITION_KINDS[pick(4)] ?? "name";
      return { kind, value: values[kind][pick(values[kind].length)] ?? "" };
    }),
  }));
  const input: PlanInput = { items, units, rules };
  return { input, plan: computePlan(input) };
});
out("plans", plans);

const long = (length: number) => "a".repeat(length);
const condition = (value: unknown, kind: unknown = "name") => ({ kind, value });
const ruleWith = (...conditions: unknown[]) => [{ id: "r", targetUnitId: "u", conditions }];
const RULES: readonly unknown[] = [
  [],
  {},
  null,
  ruleWith(condition(" \uFEFFa\u0085 ")),
  ruleWith(condition(` ${long(100)} `)),
  ruleWith(condition(long(101))),
  ruleWith(condition("😀".repeat(50))),
  ruleWith(condition("😀".repeat(51))),
  ruleWith(condition("  ")),
  ruleWith(condition("red", "colour")),
  ruleWith(condition(3)),
  ruleWith(),
  ruleWith(...Array.from({ length: 4 }, () => condition("a"))),
  ruleWith(...Array.from({ length: 5 }, () => condition("a"))),
  [{ id: "", targetUnitId: "u", conditions: [condition("a")] }],
  [{ id: " ", targetUnitId: "u", extra: 1, conditions: [condition("a")] }],
  [{ id: "r", conditions: [condition("a")] }],
  Array.from({ length: 50 }, () => ruleWith(condition("a"))[0]),
  Array.from({ length: 51 }, () => ruleWith(condition("a"))[0]),
];
out(
  "rules",
  RULES.map((input) => {
    const parsed = rulesSchema.safeParse(input);
    if (parsed.success) return { input, rules: parsed.data };
    const [issue] = parsed.error.issues;
    return { input, path: issue?.path.join("."), message: issue?.message };
  }),
);

const SETTINGS: readonly string[] = [
  "",
  "null",
  "[]",
  "3",
  "{}",
  '{"currency":"EUR"}',
  '{"currency":"eur"}',
  '{"currency":"EUR","marketplace":null}',
  '{"currency":"EUR","marketplace":"nope"}',
  '{"currency":"EUR","theme":"dark"}',
  '{"currency":"EUR","theme":"purple"}',
  '{"currency":"EUR","theme":"dark","colorScheme":null}',
  '{"currency":"EUR","palette":3,"defaultSort":null,"floatThreshold":5}',
  '{"currency":"EUR","palette":"tokyo-night","floatThreshold":"10","extra":true}',
];
out(
  "settings",
  SETTINGS.map((raw) => ({ raw, stored: JSON.stringify(parseStoredSettings(raw)) })),
);

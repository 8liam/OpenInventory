/** What the dashboard, trade-ups, price parsing and case statistics return. */
import { DatabaseSync } from "node:sqlite";
import { readFileSync } from "node:fs";
import { OPENING_KINDS } from "../../src/lib/cases/cases.config.ts";
import type { ItemView } from "../../src/lib/items/item.types.ts";
import { MARKETPLACES } from "../../src/lib/settings/settings.config.ts";
import { TRADE_UP } from "../../src/lib/storage/storage.config.ts";
import { buildCaseStats } from "../../server/cases/case-stats.ts";
import type { HistoryEvent, HistoryItem, HistoryPage } from "../../server/cases/cases.types.ts";
import { parseHistoryPage } from "../../server/cases/history-parser.ts";
import { buildDashboard, mergeHistories } from "../../server/dashboard.ts";
import type { ValueSnapshot } from "../../server/db/db.types.ts";
import type { Catalog } from "../../server/items/catalog.types.ts";
import type { CollectedItem } from "../../server/items/collect.ts";
import { getPriceBook, type PriceBook } from "../../server/prices/prices.ts";
import { findTradeUps } from "../../server/tradeup-finder.ts";
import {
  computeTradeUp,
  listTradeUpCandidates,
  type TradeUpCandidate,
} from "../../server/tradeup.ts";
import { seededRandom } from "./random.ts";
import { feedOverrides, NOW, temporaryDatabase, TIME_ZONE } from "./server-setup.ts";

const DAY_MS = 86_400_000;
const CURRENCY = "USD";
const PRICE_CURRENCY = "EUR";
const PRICE_KEY = `prices:v2:${PRICE_CURRENCY}:`;
const EVENT_COUNT = 400;
const HISTORY_DAYS = 45;
const SELECTIONS_PER_RARITY = 6;
const SEEDS = { events: 11, histories: 12, selections: 13 } as const;

const picker = (random: () => number) => ({
  below: (limit: number) => Math.floor(random() * limit),
  from: <T>(list: readonly T[]): T => {
    const chosen = list[Math.floor(random() * list.length)];
    if (chosen === undefined) throw new Error("Nothing to pick from");
    return chosen;
  },
});

const AWKWARD_PRICES: readonly unknown[] = [
  0,
  -1,
  "12",
  null,
  [],
  {},
  12.34,
  { price: 0 },
  { price: "9" },
  { price: 0.1 },
  { price: null, starting_at: { price: 3.3 } },
  { price: 4.4, starting_at: null, doppler: { Ruby: 10, Sapphire: 0, "Phase 1": "5" } },
  { starting_at: 7.7 },
  { starting_at: { price: 8.8, doppler: { "Phase 4": 1.1, "Phase 2": 5, "Phase 1": 6 } } },
  { starting_at: { price: 8.8, doppler: { "Phase 4": null } }, doppler: { Ruby: 3 } },
  { starting_at: { price: 8.8, doppler: null }, doppler: { Ruby: 3 } },
  { starting_at: { price: 1e-9 } },
  { last_24h: null, last_7d: 0, last_30d: 2.2 },
  { last_24h: 1.1, last_7d: 9, last_30d: 9 },
];
/** With a name listed twice: the last price wins and keeps the first place. */
const awkwardFeed = JSON.stringify(
  Object.fromEntries(AWKWARD_PRICES.map((price, index) => [`Item ${index}`, price])),
).replace(/^\{/, '{"Zed":{"price":2},"Alpha":{"price":3},"Zed":{"price":4},');

async function storedBook(marketplace: (typeof MARKETPLACES)[number]): Promise<unknown> {
  const db = temporaryDatabase();
  await getPriceBook(db, PRICE_CURRENCY, marketplace, true);
  return JSON.parse(db.getCacheStale(`${PRICE_KEY}${marketplace}`) ?? "null");
}

export async function recordPrices(): Promise<unknown[]> {
  const lines: unknown[] = [];
  for (const marketplace of MARKETPLACES)
    lines.push({ marketplace, feed: null, stored: await storedBook(marketplace) });
  for (const marketplace of MARKETPLACES) {
    feedOverrides.set(`${marketplace}.json`, awkwardFeed);
    lines.push({ marketplace, feed: awkwardFeed, stored: await storedBook(marketplace) });
  }
  feedOverrides.clear();
  return lines;
}

function histories(): ValueSnapshot[][] {
  const random = seededRandom(SEEDS.histories);
  return Array.from({ length: 3 }, () =>
    Array.from({ length: HISTORY_DAYS }, (_, index) => {
      const inventoryValue = random() * 1000;
      const storageValue = random() * 100;
      return {
        takenAt: Math.round(NOW - (HISTORY_DAYS - index - random()) * DAY_MS),
        totalValue: inventoryValue + storageValue,
        inventoryValue,
        storageValue,
        itemCount: Math.floor(random() * 500),
      };
    }),
  );
}

export function recordDashboards(groups: readonly (readonly ItemView[])[]): unknown[] {
  const series = histories();
  const bucketMs = 6 * 60 * 60 * 1000;
  const merged = mergeHistories(series, bucketMs);
  const inputs = [merged, series[0] ?? [], (series[0] ?? []).slice(-2), []];
  return [
    { series, bucketMs, merged },
    ...inputs.map((history, index) => {
      const group = index % groups.length;
      return {
        group,
        history,
        dashboard: buildDashboard({
          items: groups[group] ?? [],
          history,
          currency: CURRENCY,
          priceUpdatedAt: NOW,
          unitsLoaded: 1,
          unitsTotal: 2,
        }),
      };
    }),
  ];
}

const isCandidate = (item: CollectedItem): item is TradeUpCandidate => item.skin !== null;

/** Views are left out: the ids say which ones, and collected.jsonl pins what is in them. */
export function recordTradeUps(
  items: readonly CollectedItem[],
  catalog: Catalog,
  book: PriceBook,
): unknown[] {
  const pick = picker(seededRandom(SEEDS.selections));
  const candidates = items.filter(isCandidate);
  return [...TRADE_UP.rarityOrder, "rarity_contraband_weapon"].flatMap((rarityId) => {
    const listed = listTradeUpCandidates(candidates, rarityId, catalog, CURRENCY);
    const ids = "candidates" in listed ? listed.candidates.map((view) => view.id) : [];
    const selections = Array.from({ length: SELECTIONS_PER_RARITY }, (_, index) => {
      if (ids.length === 0) return [];
      // One StatTrak kind at a time, or most selections would only be refused.
      const wanted = index % 3 === 2 ? undefined : index % 2 === 0;
      const usable = ids.filter((id) => {
        const candidate = candidates.find((entry) => entry.view.id === id);
        return wanted === undefined || candidate?.skin.isStatTrak === wanted;
      });
      const count = 1 + pick.below(rarityId === TRADE_UP.covertRarity ? 5 : 10);
      return [
        ...new Set(
          Array.from({ length: count }, () => pick.from(usable.length > 0 ? usable : ids)),
        ),
      ];
    });
    return [
      { rarityId, listed: "candidates" in listed ? ids : listed },
      ...selections.map((selected) => ({
        rarityId,
        selected,
        odds: computeTradeUp(candidates, selected, rarityId, catalog, book, CURRENCY),
      })),
      ...(["all", "normal", "stattrak"] as const).flatMap((statTrak) =>
        [true, false].map((includeStorage) => {
          const options = { rarityId, statTrak, includeStorage };
          const found = findTradeUps(candidates, options, catalog, book, CURRENCY);
          const results = found.results.map(({ inputs: _inputs, ...result }) => result);
          return { options, found: { ...found, results } };
        }),
      ),
    ];
  });
}

function seedEvents(): HistoryEvent[] {
  const db = new DatabaseSync(":memory:");
  for (const file of ["schema.sql", "seed.sql"])
    db.exec(readFileSync(new URL(`../../fixtures/parity/${file}`, import.meta.url), "utf8"));
  const rows = db.prepare("SELECT event_json FROM history_events ORDER BY event_id").all();
  return rows.map((row) => JSON.parse(String(row["event_json"])) as HistoryEvent);
}

/** The fixture's openings dealt again with other rewards, spread over two years. */
export function recordCaseStats(): unknown {
  const templates = seedEvents();
  const pick = picker(seededRandom(SEEDS.events));
  const events = Array.from({ length: EVENT_COUNT }, (_, index): HistoryEvent => {
    const template = pick.from(templates);
    const gained = template.gained.map((item): HistoryItem => ({
      ...item,
      color: pick.from(templates).gained[0]?.color ?? null,
    }));
    return {
      ...template,
      id: `event-${String(index).padStart(3, "0")}`,
      occurredAt: NOW - pick.below(2 * 365) * DAY_MS + pick.below(24) * 3_600_000,
      gained,
    };
  }).sort((a, b) => b.occurredAt - a.occurredAt || (a.id < b.id ? 1 : -1));
  return {
    timeZone: TIME_ZONE,
    events,
    stats: OPENING_KINDS.map((kind) => ({ kind, stats: buildCaseStats(events, kind) })),
  };
}

export function recordHistoryPages(): unknown[] {
  const url = new URL("../../server/cases/fixtures/history-page.json", import.meta.url);
  const page = JSON.parse(readFileSync(url, "utf8")) as HistoryPage;
  return [{ timeZone: TIME_ZONE, events: parseHistoryPage(page) }];
}

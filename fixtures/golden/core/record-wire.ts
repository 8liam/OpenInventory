/**
 * Records the JSON the TypeScript server sends, for `crates/core/tests/wire.rs`.
 *
 *   node --import ./fixtures/golden/core/register.ts fixtures/golden/core/record-wire.ts
 *
 * `wire/server.json` comes from the real server functions, one compact string per response, so key
 * order and number formatting are the server's own. `wire/fixtures.json` holds the test fixtures
 * and the site's mocks, whose key order is only the author's.
 */
import { writeFileSync } from "node:fs";
import { createAccountManager } from "../../../server/accounts/account-manager.ts";
import { buildCaseStats } from "../../../server/cases/case-stats.ts";
import type { HistoryEvent, HistoryItem } from "../../../server/cases/cases.types.ts";
import { buildDashboard } from "../../../server/dashboard.ts";
import { loadCatalog, readUInt32 } from "../../../server/items/catalog.ts";
import { collectItems } from "../../../server/items/collect.ts";
import type { PriceBook } from "../../../server/prices/prices.ts";
import { createSnapshotStore } from "../../../server/steam/steam.store.ts";
import type { GcItem, StorageGateway } from "../../../server/steam/steam.types.ts";
import { findTradeUps } from "../../../server/tradeup-finder.ts";
import {
  computeTradeUp,
  listTradeUpCandidates,
  type TradeUpCandidate,
} from "../../../server/tradeup.ts";
import { buildWatchlistEntries, toCatalogItem } from "../../../server/watchlist/watchlist.ts";
import { casesResponse } from "../../../site/src/mock/data/cases.mock.ts";
import { DASHBOARD_MOCK } from "../../../site/src/mock/data/dashboard.mock.ts";
import { INVENTORY_MOCK, UNITS_MOCK } from "../../../site/src/mock/data/inventory.mock.ts";
import { tradeUpOdds } from "../../../site/src/mock/data/tradeup.mock.ts";
import type { AuthState, TransferState } from "../../../src/lib/storage/storage.types.ts";
import { FINAL_OFFER_POINTS, GC_ATTRIBUTE } from "../../../src/lib/storage/storage.config.ts";
import { makeCaseStats, makeDashboard, makeItem, makeOpening } from "../../../test/fixtures.ts";

const NOW = Date.UTC(2026, 9, 19, 18, 38, 28);
const FAR_FUTURE = Date.UTC(2999, 0, 1);
const STEAM_ID = "76561198000000000";
const IMAGE = "https://community.akamai.steamstatic.com/economy/image/abc";
const CURRENCY = "USD";
const RARE = "rarity_rare_weapon";
const MYTHICAL = "rarity_mythical_weapon";

const skin = (id: string, paint: string, rarity: string, extra: object = {}) => ({
  id,
  skin_id: id,
  name: `AK-47 | ${id}`,
  market_hash_name: `AK-47 | ${id} (Factory New)`,
  image: IMAGE,
  weapon: { weapon_id: 7 },
  paint_index: paint,
  category: { name: "Rifles" },
  rarity: { id: rarity, name: "Mil-Spec", color: "#4b69ff" },
  wear: { name: "Factory New" },
  min_float: 0,
  max_float: 0.7,
  stattrak: false,
  souvenir: false,
  ...extra,
});
const named = (name: string, def_index: string, extra: object = {}) => ({
  name,
  market_hash_name: name,
  def_index,
  image: IMAGE,
  rarity: { id: "r", name: "High Grade", color: "#4b69ff" },
  ...extra,
});
const FILES: Readonly<Record<string, readonly unknown[]>> = {
  skins_not_grouped: [skin("Alpha", "44", RARE), skin("Beta", "45", MYTHICAL)],
  stickers: [named("Sticker | Crown (Foil)", "101"), named("Sticker | Unpriced", "102")],
  keychains: [named("Charm | Lil' Ava", "5")],
  highlights: [named("Souvenir Charm | Austin | Ace", "9", { video: "https://x.test/v.webm" })],
  crates: [named("Sealed Dead Hand Terminal", "7007"), named("Dreams & Nightmares Case", "4818")],
  music_kits: [named('Music Kit | "Ünïcode" ★', "3")],
  collections: [
    { id: "c1", name: "The Alpha Collection", contains: [{ id: "Alpha" }, { id: "Beta" }] },
  ],
};
const catalog = await loadCatalog({
  getCache: (key: string) => {
    const file = Object.keys(FILES).find((name) => key.endsWith(name));
    return JSON.stringify(file ? FILES[file] : []);
  },
  getCacheStale: () => undefined,
  setCache: () => undefined,
  replaceCacheValue: () => undefined,
});

const attribute = (def_index: number, value: number) => {
  const bytes = Buffer.alloc(4);
  bytes.writeUInt32LE(value);
  return { def_index, value: 0, value_bytes: bytes };
};
const gcItem = (id: string, def_index: number, extra: object = {}): GcItem =>
  ({ id, def_index, quality: 4, attribute: [], ...extra }) as unknown as GcItem;

const EXPIRES_SECONDS = 1_800_000_000;
const INVENTORY = [
  gcItem("1", 7, {
    paint_index: 44,
    paint_seed: 661,
    paint_wear: 0.000012340000000000001,
    custom_name: '=SUM("a")\n\u0001',
    stickers: [
      { slot: 0, sticker_id: 101 },
      { slot: 1, sticker_id: 102 },
    ],
    attribute: [
      attribute(GC_ATTRIBUTE.keychainId, 5),
      attribute(GC_ATTRIBUTE.keychainPattern, 42),
      attribute(GC_ATTRIBUTE.killEater, 3),
    ],
    tradable_after: new Date(FAR_FUTURE),
  }),
  gcItem("2", 7, { paint_index: 9999, paint_wear: 0.5 }),
  gcItem("3", 1209, { stickers: [{ slot: 0, sticker_id: 101 }] }),
  gcItem("4", 1355, {
    attribute: [
      attribute(GC_ATTRIBUTE.keychainHighlight, 9),
      attribute(GC_ATTRIBUTE.keychainPattern, 7),
    ],
  }),
  gcItem("5", 7007),
  gcItem("6", 7007, {
    attribute: [
      attribute(GC_ATTRIBUTE.expirationDate, EXPIRES_SECONDS),
      attribute(GC_ATTRIBUTE.questPointsRemaining, FINAL_OFFER_POINTS),
    ],
  }),
  gcItem("7", 1314, { attribute: [attribute(GC_ATTRIBUTE.musicId, 3)] }),
];
const inputs = (from: number, count: number) =>
  Array.from({ length: count }, (_, i) =>
    gcItem(String(from + i), 7, { paint_index: 44, paint_seed: i, paint_wear: 0.01 + i / 300 }),
  );
const UNITS = [{ id: "unit-1", name: "Überlauf", items: [gcItem("8", 4818), ...inputs(100, 11)] }];

const PRICES: readonly (readonly [string, number])[] = [
  ["AK-47 | Alpha (Factory New)", 12.5],
  ["AK-47 | Beta (Factory New)", 199.99],
  ["Sticker | Crown (Foil)", 1_000],
  ["Charm | Lil' Ava", 0.1 + 0.2],
  ["Dreams & Nightmares Case", 0.0000015],
];
const book = {
  byName: new Map(PRICES.map(([name, price]) => [name, { price }])),
  fetchedAt: NOW,
} as unknown as PriceBook;
const gateway = {
  getSteamId: () => STEAM_ID,
  getInventory: () => INVENTORY,
  getUnits: () => UNITS,
} as unknown as StorageGateway;

const collected = collectItems(gateway, catalog, book, new Map([["1", "Trade for the Howl"]]));
const items = collected.map(({ view }) => view);
const candidates = collected.filter(
  (entry): entry is TradeUpCandidate => entry.skin !== null && entry.view.stickers.length === 0,
);
const picked = candidates.slice(0, 10).map(({ view }) => view.id);

const offers = [INVENTORY[0], UNITS[0]?.items[1]].flatMap((raw) => {
  if (!raw) return [];
  const { view } = catalog.describe(raw);
  // The object server/index.ts builds for a Terminal's offers.
  return [
    {
      ...view,
      purchaseCost: readUInt32(raw, GC_ATTRIBUTE.purchasePrice) ?? null,
      price: view.marketHashName ? (book.byName.get(view.marketHashName)?.price ?? null) : null,
    },
  ];
});

const reward = (name: string, color: string | null): HistoryItem => ({
  name,
  color,
  icon: "icon",
  type: "CSGO_Type_Rifle",
  wear: null,
  statTrak: name.startsWith("StatTrak"),
  collection: null,
});
const container = { ...reward("Test Case", "b0c3d9"), type: "CSGO_Type_WeaponCase", icon: null };
const opening = (id: number, item: HistoryItem, at: number): HistoryEvent => ({
  id: `history${id}`,
  occurredAt: at,
  description: "Unlocked a container",
  lost: [container],
  gained: [item],
});
const events = [
  opening(3, reward("StatTrak™ AK-47 | Redline", "eb4b4b"), Date.UTC(2026, 3, 4)),
  opening(2, reward("★ Karambit | Fade", "eb4b4b"), Date.UTC(2026, 1, 3)),
  opening(1, reward("P250 | Sand Dune", null), Date.UTC(2026, 0, 2)),
];

const AUTH_STATES: readonly AuthState[] = [
  { status: "signed-out" },
  { status: "idle" },
  { status: "qr-pending", qrSvg: '<svg viewBox="0 0 1 1"/>' },
  { status: "connecting", detail: "Signing in…" },
  { status: "ready", displayName: null },
  { status: "ready", displayName: "bossman" },
  { status: "error", message: "No" },
];
const names = { fromName: "Inventory", toName: "Unit A" } as const;
const TRANSFERS: readonly TransferState[] = [
  { status: "idle" },
  { status: "running", total: 3, done: 1, ...names, plan: null },
  { status: "running", total: 3, done: 1, ...names, plan: { step: 1, steps: 2 } },
  {
    status: "finished",
    total: 3,
    done: 2,
    ...names,
    cancelled: true,
    failures: [{ itemId: "9", name: "P250", reason: "Timed out" }],
    plan: { step: 2, steps: 2 },
  },
];
function snapshotOf(auth: AuthState, transfer: TransferState) {
  const store = createSnapshotStore();
  store.setUnits([{ id: "unit-1", name: "Unit A", itemCount: 12 }]);
  store.markLoaded("unit-1");
  store.setAuth(auth);
  store.setTransfer(transfer);
  if (auth.status === "error") store.setSyncError("CS2 is running");
  return store.getSnapshot();
}
const snapshots = [
  ...AUTH_STATES.map((auth) => snapshotOf(auth, { status: "idle" })),
  ...TRANSFERS.map((transfer) => snapshotOf({ status: "idle" }, transfer)),
];
const manager = (tracked: boolean) =>
  createAccountManager({
    db: {
      addAccount: () => undefined,
      listAccounts: () =>
        tracked
          ? [
              { steamId: STEAM_ID, label: "trade", addedAt: NOW },
              { steamId: "76561198000000001", label: null, addedAt: NOW + 1 },
            ]
          : [],
    } as never,
    sessions: {} as never,
    saved: tracked
      ? ([
          { steamId: STEAM_ID, displayName: "saved name" },
          { steamId: "76561198000000001" },
        ] as never)
      : [],
    createGateway: () =>
      ({
        subscribe: () => () => undefined,
        onReady: () => undefined,
        getSnapshot: () => snapshotOf({ status: "idle" }, { status: "idle" }),
      }) as never,
  }).getSnapshot();

const sources = {
  look: catalog.marketItem,
  price: (hash: string) => book.byName.get(hash)?.price ?? null,
};
const watched = ["Dreams & Nightmares Case", "Sticker | Unpriced", "Gone"];
const history = [
  { takenAt: NOW - 86_400_000 * 8, totalValue: 90, inventoryValue: 50, storageValue: 40 },
  { takenAt: NOW - 86_400_000, totalValue: 100.25, inventoryValue: 60, storageValue: 40.25 },
].map((point) => ({ ...point, itemCount: 1 }));

const odds = (ids: readonly string[]) =>
  computeTradeUp(candidates, ids, RARE, catalog, book, CURRENCY);
const server = {
  inventory: { items, currency: CURRENCY, priceUpdatedAt: book.fetchedAt },
  terminalOffers: { offers, isFinalOffer: false, currency: CURRENCY },
  dashboard: buildDashboard({
    items,
    history,
    currency: CURRENCY,
    priceUpdatedAt: null,
    unitsLoaded: 1,
    unitsTotal: 2,
    now: NOW,
  }),
  candidates: listTradeUpCandidates(candidates, RARE, catalog, CURRENCY),
  candidatesRefused: listTradeUpCandidates(candidates, "nope", catalog, CURRENCY),
  odds: odds(picked),
  oddsRefused: odds([]),
  finder: findTradeUps(
    candidates,
    { rarityId: RARE, statTrak: "all", includeStorage: true },
    catalog,
    book,
    CURRENCY,
  ),
  caseStats: buildCaseStats(events, "case"),
  dropStats: buildCaseStats(events, "drop"),
  appSnapshot: manager(true),
  emptyAppSnapshot: manager(false),
  watchlist: {
    entries: buildWatchlistEntries(
      watched.map((marketHashName, i) => ({
        marketHashName,
        addedAt: NOW,
        addedPrice: i === 0 ? { price: 2, currency: "EUR", marketplace: "steam" } : null,
      })),
      sources,
      new Map([["Dreams & Nightmares Case", 1]]),
    ),
    currency: CURRENCY,
    marketplace: "buff163",
    priceUpdatedAt: NOW,
  },
  watchlistSearch: {
    results: watched.map((name) => toCatalogItem(name, sources)),
    currency: CURRENCY,
  },
};

const SITE_ITEMS = 40;
const fixtures = {
  items: [makeItem(), ...INVENTORY_MOCK.slice(0, SITE_ITEMS)],
  units: UNITS_MOCK,
  dashboards: [makeDashboard({ history: [] }), DASHBOARD_MOCK],
  caseStats: [makeCaseStats({ recent: [makeOpening()] })],
  cases: [casesResponse("case"), casesResponse("capsule")],
  odds: [tradeUpOdds([]), tradeUpOdds(INVENTORY_MOCK.map((item) => item.id))],
};

const out = (name: string, value: unknown) =>
  writeFileSync(
    new URL(`./wire/${name}.json`, import.meta.url),
    `${JSON.stringify(value, null, 2)}\n`,
  );
const compact = Object.fromEntries(
  Object.entries(server).map(([name, value]) => [name, JSON.stringify(value)]),
);
out("server", { ...compact, snapshots: snapshots.map((snapshot) => JSON.stringify(snapshot)) });
out("fixtures", fixtures);

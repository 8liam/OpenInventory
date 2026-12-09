/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { test, type TestContext } from "node:test";
import { ITEM_DATA } from "../../src/lib/storage/storage.config.ts";
import { isSlim } from "./catalog-project.ts";
import {
  CACHE_REWRITE_DELAY_MS,
  CATALOG_FIELDS,
  CATALOG_FIELDS_KEY_PREFIX,
  CATALOG_FIELDS_SIGNATURE,
  NON_ASCII,
} from "./catalog.config.ts";
import { buildDefCategoryIndex, loadCatalog } from "./catalog.ts";
import type { CatalogCache, NamedRecord } from "./catalog.types.ts";

const CORRUPT_ROW = "{not json";
const NON_ARRAY_ROW = "{}";
const HTML_BODY = "<!doctype html><title>Maintenance</title>";
const HTTP_OK = 200;
const STICKER_FILE = "stickers";
const STICKER_HASH = "Sticker | Fixture";
const OLD_FIELD_LIST = JSON.stringify(["name"]);
const STICKER: NamedRecord = {
  name: STICKER_HASH,
  market_hash_name: STICKER_HASH,
  image: "https://cdn.example.test/fixture.png",
};

/** A cache that serves `fresh` while within TTL and `stale` once expired, and records writes. */
function cacheStub(
  fresh: string | undefined,
  stale: string | undefined | ((key: string) => string | undefined),
) {
  const writes = new Map<string, string>();
  const cache: CatalogCache = {
    getCache: () => fresh,
    getCacheStale: (key) => (typeof stale === "function" ? stale(key) : stale),
    setCache: (key, value) => void writes.set(key, value),
    replaceCacheValue: (key, value) => void writes.set(key, value),
  };
  return { cache, writes };
}

function silenceWarnings(t: TestContext): void {
  t.mock.method(console, "warn", () => undefined);
}

function offline(t: TestContext): void {
  t.mock.method(globalThis, "fetch", () => Promise.reject(new Error("offline")));
}

/** Serves the fixture sticker for stickers.json and an empty list for every other file. */
function online(t: TestContext): void {
  t.mock.method(globalThis, "fetch", (url: string) => {
    const body = url.endsWith(`/${STICKER_FILE}.json`) ? [STICKER] : [];
    return Promise.resolve(Response.json(body));
  });
}

test("first source wins on overlapping def indexes and unlisted ones are absent", () => {
  const index = buildDefCategoryIndex([
    ["Container", [{ def_index: "10" }, { def_index: 11 }]],
    ["Key", [{ def_index: "10" }, { def_index: "12" }]],
    ["Tool", [{ def_index: "12" }, {}, { def_index: "13" }]],
  ] as never);
  assert.equal(index.get(10), "Container");
  assert.equal(index.get(11), "Container");
  assert.equal(index.get(12), "Key");
  assert.equal(index.get(13), "Tool");
  assert.equal(index.has(99), false);
});

test("corrupt cache rows fall back to an empty catalog instead of throwing", async (t) => {
  silenceWarnings(t);
  offline(t);
  await assert.doesNotReject(loadCatalog(cacheStub(CORRUPT_ROW, CORRUPT_ROW).cache));
});

test("a corrupt fresh row is refetched and the fetched data is used and cached", async (t) => {
  silenceWarnings(t);
  online(t);
  const { cache, writes } = cacheStub(CORRUPT_ROW, CORRUPT_ROW);
  const catalog = await loadCatalog(cache);
  assert.equal(catalog.skinImage(STICKER_HASH), STICKER.image);
  assert.deepEqual(JSON.parse(writes.get(`${ITEM_DATA.cachePrefix}${STICKER_FILE}`) ?? ""), [
    STICKER,
  ]);
});

/** Loads with `raw` as the cached stickers row, then runs the deferred rewrite. */
async function loadSticker(t: TestContext, raw: string, replace?: () => void) {
  offline(t);
  silenceWarnings(t);
  t.mock.timers.enable({ apis: ["setTimeout"] });
  const key = `${ITEM_DATA.cachePrefix}${STICKER_FILE}`;
  const { cache, writes } = cacheStub(undefined, undefined);
  const catalog = await loadCatalog({
    ...cache,
    getCache: (name) => (name === key ? raw : "[]"),
    ...(replace ? { replaceCacheValue: replace } : {}),
  });
  const before = writes.get(key);
  t.mock.timers.tick(CACHE_REWRITE_DELAY_MS);
  return { catalog, before, after: writes.get(key) };
}

test("a full cached row is rewritten slim, only after start-up", async (t) => {
  const { before, after } = await loadSticker(
    t,
    JSON.stringify([{ ...STICKER, description: "long" }]),
  );
  assert.equal(before, undefined);
  assert.deepEqual(JSON.parse(after ?? ""), [STICKER]);
});

test("a slim row is left alone", async (t) => {
  const { after } = await loadSticker(t, JSON.stringify([STICKER]));
  assert.equal(after, undefined);
});

test("fetched rows are cached ASCII-escaped, with the same values", async (t) => {
  const starred = { ...STICKER, name: "★ Karambit 😀" };
  t.mock.method(globalThis, "fetch", (url: string) =>
    Promise.resolve(Response.json(url.endsWith(`/${STICKER_FILE}.json`) ? [starred] : [])),
  );
  const { cache, writes } = cacheStub(undefined, undefined);
  await loadCatalog(cache);
  const written = writes.get(`${ITEM_DATA.cachePrefix}${STICKER_FILE}`) ?? "";
  assert.equal(written.search(NON_ASCII), -1);
  assert.deepEqual(JSON.parse(written), [starred]);
});

test("a failed rewrite keeps the cached rows", async (t) => {
  const raw = JSON.stringify([{ ...STICKER, description: "long" }]);
  const { catalog } = await loadSticker(t, raw, () => {
    throw new Error("database is locked");
  });
  assert.equal(catalog.skinImage(STICKER_HASH), STICKER.image);
});

test("slimness is judged through nested records and lists", () => {
  assert.equal(isSlim({ name: "a", rarity: null, contains: [] }, CATALOG_FIELDS), true);
  assert.equal(isSlim({ name: "a", description: "long" }, CATALOG_FIELDS), false);
  assert.equal(isSlim({ rarity: { id: "r", extra: 1 } }, CATALOG_FIELDS), false);
  assert.equal(isSlim({ contains: [{ id: "x", name: "unread" }] }, CATALOG_FIELDS), false);
});

/** A key-value cache where every row is fresh, for tests that follow the field-list record. */
function mapCache(store: Map<string, string>): CatalogCache {
  return {
    getCache: (name) => store.get(name) ?? "[]",
    getCacheStale: (name) => store.get(name),
    setCache: (name, value) => void store.set(name, value),
    replaceCacheValue: (name, value) => void store.set(name, value),
  };
}

test("rows cut with another field list are refetched and marked current", async (t) => {
  silenceWarnings(t);
  online(t);
  const older = { ...STICKER, image: "https://cdn.example.test/old.png" };
  const store = new Map([
    [`${ITEM_DATA.cachePrefix}${STICKER_FILE}`, JSON.stringify([older])],
    [`${CATALOG_FIELDS_KEY_PREFIX}${STICKER_FILE}`, OLD_FIELD_LIST],
  ]);
  assert.equal((await loadCatalog(mapCache(store))).skinImage(STICKER_HASH), STICKER.image);
  assert.equal(store.get(`${CATALOG_FIELDS_KEY_PREFIX}${STICKER_FILE}`), CATALOG_FIELDS_SIGNATURE);
});

test("rows cut with another field list are still used when offline", async (t) => {
  silenceWarnings(t);
  offline(t);
  const older = { ...STICKER, image: "https://cdn.example.test/old.png" };
  const store = new Map([
    [`${ITEM_DATA.cachePrefix}${STICKER_FILE}`, JSON.stringify([older])],
    [`${CATALOG_FIELDS_KEY_PREFIX}${STICKER_FILE}`, OLD_FIELD_LIST],
  ]);
  assert.equal((await loadCatalog(mapCache(store))).skinImage(STICKER_HASH), older.image);
});

test("rows marked with the current field list are used without a fetch", async (t) => {
  silenceWarnings(t);
  const fetch = t.mock.method(globalThis, "fetch", () => Promise.reject(new Error("offline")));
  const store = new Map([
    [`${ITEM_DATA.cachePrefix}${STICKER_FILE}`, JSON.stringify([STICKER])],
    [`${CATALOG_FIELDS_KEY_PREFIX}${STICKER_FILE}`, CATALOG_FIELDS_SIGNATURE],
  ]);
  await loadCatalog(mapCache(store));
  assert.equal(fetch.mock.callCount(), 0);
});

test("a corrupt stale row with a failing fetch yields an empty catalog", async (t) => {
  silenceWarnings(t);
  offline(t);
  const catalog = await loadCatalog(cacheStub(undefined, CORRUPT_ROW).cache);
  assert.equal(catalog.skinImage(STICKER_HASH), null);
});

test("valid JSON that is not an array is treated as corrupt", async (t) => {
  silenceWarnings(t);
  offline(t);
  // `{}` used to slip through as a "list" and crash on iteration.
  await assert.doesNotReject(loadCatalog(cacheStub(NON_ARRAY_ROW, NON_ARRAY_ROW).cache));
});

test("a 200 with a non-array body is not cached and stale data is kept", async (t) => {
  silenceWarnings(t);
  t.mock.method(globalThis, "fetch", () =>
    Promise.resolve(new Response(HTML_BODY, { status: HTTP_OK })),
  );
  const staleStickers = JSON.stringify([STICKER]);
  const { cache, writes } = cacheStub(undefined, (key) =>
    key.endsWith(STICKER_FILE) ? staleStickers : undefined,
  );
  const catalog = await loadCatalog(cache);
  assert.equal(writes.size, 0);
  assert.equal(catalog.skinImage(STICKER_HASH), STICKER.image);
});

test("marketItem returns image and rarity colour for known names and lists them for search", async (t) => {
  silenceWarnings(t);
  offline(t);
  const rarity = { id: "rarity_rare", name: "High Grade", color: "#4b69ff" };
  const stickerRow = JSON.stringify([{ ...STICKER, rarity }]);
  const catalog = await loadCatalog(
    cacheStub(undefined, (key) =>
      key === `${ITEM_DATA.cachePrefix}${STICKER_FILE}` ? stickerRow : undefined,
    ).cache,
  );
  assert.deepEqual(catalog.marketItem(STICKER_HASH), {
    imageUrl: STICKER.image,
    rarityColor: rarity.color,
  });
  assert.equal(catalog.marketItem("Sticker | Unknown"), undefined);
  assert.deepEqual(catalog.marketHashNames, [STICKER_HASH]);
});

test("marketItem gives a vanilla knife its category's rarity colour, as describe() does", async (t) => {
  silenceWarnings(t);
  offline(t);
  const covert = { id: "rarity_ancient_weapon", name: "Covert", color: "#eb4b4b" };
  const knives = { name: "Knives" };
  const painted = {
    name: "★ Karambit | Fade (Factory New)",
    market_hash_name: "★ Karambit | Fade (Factory New)",
    category: knives,
    rarity: covert,
    weapon: { weapon_id: 507, name: "Karambit" },
    paint_index: "38",
  };
  const vanilla = { name: "★ Karambit", market_hash_name: "★ Karambit", category: knives };
  const rows = new Map([
    [`${ITEM_DATA.cachePrefix}skins_not_grouped`, JSON.stringify([painted])],
    [`${ITEM_DATA.cachePrefix}base_weapons`, JSON.stringify([vanilla])],
  ]);
  const catalog = await loadCatalog(cacheStub(undefined, (key) => rows.get(key)).cache);
  assert.equal(catalog.marketItem(vanilla.market_hash_name)?.rarityColor, covert.color);
});

const FULL_SKIN = {
  id: "skin-1",
  skin_id: "skin-1",
  name: "AK-47 | Redline (Field-Tested)",
  description: "long text nobody reads",
  market_hash_name: "AK-47 | Redline (Field-Tested)",
  image: "https://cdn.example.test/redline.png",
  weapon: { weapon_id: 7, name: "AK-47" },
  paint_index: "282",
  wear: { id: "wear_2", name: "Field-Tested" },
  rarity: null,
  crates: [{ id: "crate-1", name: "Crate" }],
};
const SKIN_KEY = `${ITEM_DATA.cachePrefix}skins_not_grouped`;

test("fetched rows are cached with only the fields the server reads", async (t) => {
  t.mock.method(globalThis, "fetch", (url: string) =>
    Promise.resolve(Response.json(url.endsWith("/skins_not_grouped.json") ? [FULL_SKIN] : [])),
  );
  const { cache, writes } = cacheStub(undefined, undefined);
  const catalog = await loadCatalog(cache);
  assert.deepEqual(JSON.parse(writes.get(SKIN_KEY) ?? ""), [
    {
      id: "skin-1",
      skin_id: "skin-1",
      name: FULL_SKIN.name,
      market_hash_name: FULL_SKIN.market_hash_name,
      image: FULL_SKIN.image,
      weapon: { weapon_id: 7 },
      paint_index: "282",
      wear: { name: "Field-Tested" },
      rarity: null,
    },
  ]);
  assert.equal(catalog.skinImage(FULL_SKIN.market_hash_name), FULL_SKIN.image);
});

test("a full row cached by an older version still loads", async (t) => {
  silenceWarnings(t);
  offline(t);
  const catalog = await loadCatalog(
    cacheStub(undefined, (key) => (key === SKIN_KEY ? JSON.stringify([FULL_SKIN]) : undefined))
      .cache,
  );
  const { view } = catalog.describe({ id: "1", def_index: 7, paint_index: 282, paint_wear: 0.2 });
  assert.equal(view.name, FULL_SKIN.name);
  assert.equal(view.imageUrl, FULL_SKIN.image);
});

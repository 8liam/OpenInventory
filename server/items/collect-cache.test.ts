/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { describe, test } from "node:test";
import type { StorageSnapshot } from "../../src/lib/storage/storage.types.ts";
import type { PriceBook } from "../prices/prices.ts";
import type { GcItem, StorageGateway, UnitContents } from "../steam/steam.types.ts";
import type { Catalog, DescribedItem } from "./catalog.types.ts";
import { COLLECT_CACHE } from "./collect-cache.config.ts";
import { createCollectCache } from "./collect-cache.ts";
import type { CollectRequest } from "./collect-cache.types.ts";

const ACCOUNT = "76561198000000001";
const OTHER_ACCOUNT = "76561198000000002";
const UNIT = "900";
const NOW = 1_800_000_000_000;
const HOLD_MS = 60_000;
const CURRENCY = "USD";

type Account = {
  inventory: GcItem[];
  units: UnitContents[];
  revision: number;
};

function item(id: string, extra: Partial<GcItem> = {}): GcItem {
  return { id, def_index: 1, ...extra };
}

/** Only what the cache reads; anything else is never called. */
function gatewayFor(steamId: string, account: Account): StorageGateway {
  const read: Pick<StorageGateway, "getSteamId" | "getInventory" | "getUnits" | "getSnapshot"> = {
    getSteamId: () => steamId,
    getInventory: () => account.inventory,
    getUnits: () => account.units,
    getSnapshot: () => ({ revision: account.revision }) as StorageSnapshot,
  };
  return read as StorageGateway;
}

/** Decodes just the fields the cache can get wrong, with the same trade hold rule as the catalog. */
const catalog = {
  describe: (raw: GcItem): DescribedItem => {
    const held = raw.tradable_after?.getTime() ?? 0;
    return {
      skin: null,
      view: {
        id: raw.id,
        name: raw.custom_name ?? `Item ${raw.id}`,
        marketHashName: "Fixture",
        stickers: [],
        charms: [],
        tradableAfter: held > Date.now() ? held : null,
      } as unknown as DescribedItem["view"],
    };
  },
} as Catalog;

function bookAt(price: number, fetchedAt = NOW): PriceBook {
  return { byName: new Map([["Fixture", { price }]]), fetchedAt };
}

function setup() {
  const account: Account = {
    inventory: [item("1"), item("2")],
    units: [{ id: UNIT, name: "Unit", items: [item("3")] }],
    revision: 1,
  };
  const gateway = gatewayFor(ACCOUNT, account);
  const notes = new Map<string, string>();
  const cache = createCollectCache();
  const request: CollectRequest = {
    catalog,
    book: bookAt(10),
    loadNotes: () => new Map(notes),
    scope: "USD:skinport",
  };
  const body = (over: Partial<CollectRequest> = {}, gateways = [gateway]) =>
    JSON.parse(cache.itemsBody(gateways, { ...request, ...over }, CURRENCY).toString("utf8")) as {
      items: {
        id: string;
        name: string;
        price: number;
        note: string | null;
        locationId: string;
        locationName: string;
        accountId: string;
        tradableAfter: number | null;
      }[];
      priceUpdatedAt: number;
    };
  return { account, gateway, notes, cache, request, body };
}

describe("collect cache", () => {
  test("reuses items and body while nothing changes", () => {
    const { cache, gateway, request } = setup();
    assert.equal(cache.collect(gateway, request), cache.collect(gateway, request));
    assert.equal(
      cache.itemsBody([gateway], request, CURRENCY),
      cache.itemsBody([gateway], request, CURRENCY),
    );
  });

  test("shows a note added, edited and removed", () => {
    const { notes, body } = setup();
    assert.equal(body().items[0]?.note, null);
    notes.set("1", "keep");
    assert.equal(body().items[0]?.note, "keep");
    notes.set("1", "sell");
    assert.equal(body().items[0]?.note, "sell");
    notes.delete("1");
    assert.equal(body().items[0]?.note, null);
  });

  test("shows a move into a unit", () => {
    const { account, body } = setup();
    body();
    const [moved, ...rest] = account.inventory;
    assert.ok(moved);
    account.inventory = rest;
    account.units = [
      { id: UNIT, name: "Unit", items: [...(account.units[0]?.items ?? []), moved] },
    ];
    assert.equal(body().items.find((i) => i.id === "1")?.locationId, UNIT);
  });

  test("shows a unit rename", () => {
    const { account, body } = setup();
    body();
    account.units = account.units.map((unit) => ({ ...unit, name: "Knives" }));
    assert.equal(body().items.find((i) => i.id === "3")?.locationName, "Knives");
  });

  test("shows an item replaced in place without a revision change", () => {
    const { account, body } = setup();
    body();
    account.inventory[0] = item("1", { custom_name: "Renamed" });
    assert.equal(body().items[0]?.name, "Renamed");
  });

  test("shows an inventory replaced by a new session without a revision change", () => {
    const { account, body } = setup();
    body();
    account.inventory = [item("1"), item("4")];
    assert.deepEqual(
      body().items.map((i) => i.id),
      ["1", "4", "3"],
    );
  });

  test("decodes again when the revision changes", () => {
    const { account, cache, gateway, request } = setup();
    const before = cache.collect(gateway, request);
    account.revision += 1;
    assert.notEqual(cache.collect(gateway, request), before);
  });

  test("shows a price refresh in the same scope", () => {
    const { body } = setup();
    assert.equal(body().items[0]?.price, 10);
    const next = body({ book: bookAt(12, NOW + 1) });
    assert.equal(next.items[0]?.price, 12);
    assert.equal(next.priceUpdatedAt, NOW + 1);
  });

  test("keeps currencies and marketplaces apart", () => {
    const { body } = setup();
    const euro = { book: bookAt(9), scope: "EUR:skinport" };
    const buff = { book: bookAt(7), scope: "USD:buff163" };
    assert.equal(body().items[0]?.price, 10);
    assert.equal(body(euro).items[0]?.price, 9);
    assert.equal(body(buff).items[0]?.price, 7);
    assert.equal(body().items[0]?.price, 10);
  });

  test("follows accounts being added, removed and signed in again", () => {
    const { gateway, body } = setup();
    const other = gatewayFor(OTHER_ACCOUNT, { inventory: [item("8")], units: [], revision: 1 });
    assert.equal(body().items.length, 3);
    assert.equal(body({}, [gateway, other]).items.length, 4);
    assert.deepEqual(
      body({}, [other]).items.map((i) => i.accountId),
      [OTHER_ACCOUNT],
    );
    assert.equal(body({}, []).items.length, 0);
    // A new login builds a new gateway whose revision can match the old one.
    const again = gatewayFor(ACCOUNT, { inventory: [item("9")], units: [], revision: 1 });
    assert.deepEqual(
      body({}, [again]).items.map((i) => i.id),
      ["9"],
    );
  });

  test("clears a trade hold the moment it ends", (t) => {
    t.mock.timers.enable({ apis: ["Date"], now: NOW });
    const { account, body } = setup();
    account.inventory = [item("1", { tradable_after: new Date(NOW + HOLD_MS) })];
    assert.equal(body().items[0]?.tradableAfter, NOW + HOLD_MS);
    t.mock.timers.setTime(NOW + HOLD_MS - 1);
    assert.equal(body().items[0]?.tradableAfter, NOW + HOLD_MS);
    t.mock.timers.setTime(NOW + HOLD_MS);
    assert.equal(body().items[0]?.tradableAfter, null);
  });

  test("drops the least recently used entry beyond the limit", () => {
    const { cache, gateway, request } = setup();
    const first = cache.collect(gateway, request);
    for (let i = 0; i < COLLECT_CACHE.maxEntries; i += 1)
      cache.collect(gateway, { ...request, scope: `scope-${i}` });
    assert.notEqual(cache.collect(gateway, request), first);
  });
});

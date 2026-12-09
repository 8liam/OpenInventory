/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { test } from "node:test";
import { COPY } from "~/lib/copy/copy.config";
import type { WatchlistEntry } from "~/lib/watchlist/watchlist.types";
import { watchlistChange } from "./watchlist-table.utils";

const copy = COPY.watchlist;

function entry(price: number | null, addedPrice: WatchlistEntry["addedPrice"]): WatchlistEntry {
  return {
    marketHashName: "AK-47 | Redline (Field-Tested)",
    imageUrl: null,
    rarityColor: null,
    price,
    addedAt: 0,
    addedPrice,
    ownedCount: 0,
  };
}

const ADDED = { price: 20, currency: "USD", marketplace: "steam" } as const;

test("a price in the same scope gives the amount and ratio moved", () => {
  assert.deepEqual(watchlistChange(entry(25, ADDED), "USD", "steam"), {
    status: "known",
    amount: 5,
    ratio: 0.25,
  });
  assert.deepEqual(watchlistChange(entry(15, ADDED), "USD", "steam"), {
    status: "known",
    amount: -5,
    ratio: -0.25,
  });
});

test("a zero added price has an amount but no ratio", () => {
  const change = watchlistChange(entry(3, { ...ADDED, price: 0 }), "USD", "steam");
  assert.deepEqual(change, { status: "known", amount: 3, ratio: null });
});

test("no added price or no current price is unknown, with the reason", () => {
  assert.deepEqual(watchlistChange(entry(25, null), "USD", "steam"), {
    status: "unknown",
    reason: copy.changeUnknown,
  });
  assert.deepEqual(watchlistChange(entry(null, ADDED), "USD", "steam"), {
    status: "unknown",
    reason: copy.changeNoPrice,
  });
});

test("a price taken in another currency or marketplace doesn't compare", () => {
  assert.deepEqual(watchlistChange(entry(25, ADDED), "EUR", "steam"), {
    status: "unknown",
    reason: copy.changeOtherScope("USD", COPY.settings.marketplaces.steam),
  });
  assert.deepEqual(watchlistChange(entry(25, ADDED), "USD", "skinport"), {
    status: "unknown",
    reason: copy.changeOtherScope("USD", COPY.settings.marketplaces.steam),
  });
});

test("a marketplace id this build doesn't know shows as sent", () => {
  const change = watchlistChange(entry(25, { ...ADDED, marketplace: "gone" }), "USD", "steam");
  assert.deepEqual(change, { status: "unknown", reason: copy.changeOtherScope("USD", "gone") });
});

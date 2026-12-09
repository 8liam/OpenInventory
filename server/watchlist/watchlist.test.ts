/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { test } from "node:test";
import { buildWatchlistEntries, countOwned } from "./watchlist.ts";
import type { WatchlistSources } from "./watchlist.types.ts";

const KNOWN = "AK-47 | Redline (Field-Tested)";
const DROPPED = "Retired Item";
const LOOK = { imageUrl: "https://cdn.example.test/ak.png", rarityColor: "#d32ce6" } as const;
const PRICE = 14.2;
const ADDED = { price: 10, currency: "USD", marketplace: "steam" } as const;

const sources: WatchlistSources = {
  look: (name) => (name === KNOWN ? LOOK : undefined),
  price: (name) => (name === KNOWN ? PRICE : null),
};

test("owned copies are counted per market hash name, skipping unnamed items", () => {
  const owned = countOwned([
    { marketHashName: KNOWN },
    { marketHashName: null },
    { marketHashName: KNOWN },
  ]);
  assert.deepEqual([...owned], [[KNOWN, 2]]);
});

test("entries join look, current price and owned count; dropped names fall back to nulls", () => {
  const entries = buildWatchlistEntries(
    [
      { marketHashName: KNOWN, addedAt: 1, addedPrice: ADDED },
      { marketHashName: DROPPED, addedAt: 2, addedPrice: null },
    ],
    sources,
    new Map([[KNOWN, 3]]),
  );
  assert.deepEqual(entries, [
    { marketHashName: KNOWN, ...LOOK, price: PRICE, addedAt: 1, addedPrice: ADDED, ownedCount: 3 },
    {
      marketHashName: DROPPED,
      imageUrl: null,
      rarityColor: null,
      price: null,
      addedAt: 2,
      addedPrice: null,
      ownedCount: 0,
    },
  ]);
});

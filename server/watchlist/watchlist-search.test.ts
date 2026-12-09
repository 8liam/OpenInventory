/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { test } from "node:test";
import { WATCHLIST_LIMITS } from "../../src/lib/watchlist/watchlist.config.ts";
import { createWatchlistSearch } from "./watchlist-search.ts";

const NAMES = [
  "StatTrak™ AK-47 | Redline (Field-Tested)",
  "AK-47 | Redline (Minimal Wear)",
  "AK-47 | Redline (Field-Tested)",
  "AWP | Redline (Field-Tested)",
  "AK-47 | Asiimov (Field-Tested)",
] as const;

test("every token must match, case-insensitively, in any order", () => {
  const search = createWatchlistSearch(NAMES);
  assert.deepEqual(search("redline FIELD ak"), [
    "AK-47 | Redline (Field-Tested)",
    "StatTrak™ AK-47 | Redline (Field-Tested)",
  ]);
  assert.deepEqual(search("redline nothing"), []);
});

test("prefix matches rank first, then shorter names, then alphabetical", () => {
  const search = createWatchlistSearch(NAMES);
  assert.deepEqual(search("  ak-47   |  red "), [
    "AK-47 | Redline (Field-Tested)",
    "AK-47 | Redline (Minimal Wear)",
    "StatTrak™ AK-47 | Redline (Field-Tested)",
  ]);
  assert.deepEqual(createWatchlistSearch(["Bb xy", "Ab xy", "Cc"])("xy"), ["Ab xy", "Bb xy"]);
});

test("queries outside the length limits match nothing", () => {
  const search = createWatchlistSearch(["a", "ab", "abc"]);
  assert.deepEqual(search("a".repeat(WATCHLIST_LIMITS.searchMinLength - 1)), []);
  assert.deepEqual(search(" "), []);
  assert.deepEqual(search("a".repeat(WATCHLIST_LIMITS.searchMaxLength + 1)), []);
  assert.deepEqual(search("ab"), ["ab", "abc"]);
});

test("results are capped at searchMaxResults", () => {
  const names = Array.from(
    { length: WATCHLIST_LIMITS.searchMaxResults + 5 },
    (_, i) => `Sticker | Item ${i}`,
  );
  assert.equal(createWatchlistSearch(names)("sticker").length, WATCHLIST_LIMITS.searchMaxResults);
});

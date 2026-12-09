/* oxlint-disable typescript/no-floating-promises -- node:test registers suites synchronously */
import assert from "node:assert/strict";
import { test } from "node:test";
import { WATCHLIST_LIMITS } from "../../src/lib/watchlist/watchlist.config.ts";
import {
  parseWatchlistAddRequest,
  parseWatchlistQuery,
  parseWatchlistRemoveRequest,
} from "./watchlist-request.ts";

const NAME = "AK-47 | Redline (Field-Tested)";
const VALID_ADD = { marketHashName: NAME, currency: "USD", marketplace: "steam" } as const;

test("a valid add request parses to its fields", () => {
  assert.deepEqual(parseWatchlistAddRequest(VALID_ADD), { ok: true, value: VALID_ADD });
});

test("add rejects bad names, currencies and marketplaces", () => {
  const bad: readonly unknown[] = [
    null,
    "AK",
    {},
    { ...VALID_ADD, marketHashName: "" },
    { ...VALID_ADD, marketHashName: 7 },
    { ...VALID_ADD, marketHashName: "a".repeat(WATCHLIST_LIMITS.marketHashNameMaxLength + 1) },
    { ...VALID_ADD, marketHashName: `${NAME}\n` },
    { ...VALID_ADD, marketHashName: `AK\u0000` },
    { ...VALID_ADD, marketHashName: ` ${NAME}` },
    { ...VALID_ADD, currency: "usd" },
    { ...VALID_ADD, currency: "DOLLARS" },
    { ...VALID_ADD, marketplace: "ebay" },
  ];
  for (const body of bad) assert.equal(parseWatchlistAddRequest(body).ok, false);
});

test("remove takes a name only and validates it the same way", () => {
  assert.deepEqual(parseWatchlistRemoveRequest({ marketHashName: NAME }), {
    ok: true,
    value: { marketHashName: NAME },
  });
  assert.equal(parseWatchlistRemoveRequest({ marketHashName: "a\u007f" }).ok, false);
  assert.equal(parseWatchlistRemoveRequest({}).ok, false);
});

test("the search query is trimmed, may be short or missing, but not too long", () => {
  assert.deepEqual(parseWatchlistQuery("  ak  "), { ok: true, value: "ak" });
  assert.deepEqual(parseWatchlistQuery(null), { ok: true, value: "" });
  assert.equal(parseWatchlistQuery("a".repeat(WATCHLIST_LIMITS.searchMaxLength + 1)).ok, false);
});

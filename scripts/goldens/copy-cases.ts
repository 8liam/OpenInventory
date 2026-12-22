/** Flattens COPY to `path -> string`, and calls each of its functions with recorded arguments. */
import { COPY, SEARCH_DEBOUNCE_MS } from "../../src/lib/copy/copy.config.ts";
import type { PatternTierMatch } from "../../src/lib/items/patterns/pattern-tiers.types.ts";

const TIER: PatternTierMatch = {
  weapon: "AK-47",
  finish: "Case Hardened",
  group: "Blue gem",
  label: "Blue gem",
  tier: 1,
  tierCount: 3,
  seed: 661,
};

type Args = readonly unknown[];

/** Arguments for functions that need more than one name; the counts cover singular and plural. */
const ARGUMENTS: Readonly<Record<string, readonly Args[]>> = {
  "terminal.confirmTitleFor": [["Genesis Terminal", "Main"]],
  "accounts.allSummary": [
    [2, 0],
    [3, 1],
    [4, 2],
  ],
  "accounts.optionHint": [
    ["Trade", "Connected"],
    ["", "Connected"],
    [null, "Signed out"],
  ],
  "accounts.outcome.otherAccount": [["alt", "main"]],
  "accounts.partialNotice": [[["alt"]], [["alt", "main"]]],
  "accounts.bannerFor": [["alt", "Steam is offline"]],
  "refresh.failed": [[["One.", "Two."]], [[]]],
  "refresh.skipped": [[1], [2]],
  "dashboard.pricesUpdated": [["5 minutes ago", "Buff163"]],
  "cases.unclassified": [[0], [1], [2], [1204]],
  "items.moreHighlights": [[3]],
  "items.tierDescription": [[TIER]],
  "items.tierRank": [[TIER]],
  "tradeup.selectMore": [[1], [2]],
  "watchlist.searchHint": [[2]],
  "watchlist.resultCount": [[1], [0], [25]],
  "watchlist.changeOtherScope": [["EUR", "Skinport"]],
  "watchlist.removeFailed": [["AWP | Asiimov", "Try again."]],
  "watchlist.addFailed": [["AWP | Asiimov", "Try again."]],
};
const ONE_NAME: readonly Args[] = [["AWP | Asiimov"]];

type Call = readonly [path: string, args: Args, result: string];

export function copyGolden() {
  const strings: (readonly [path: string, value: string])[] = [];
  const calls: Call[] = [];
  const visit = (value: unknown, path: string): void => {
    if (typeof value === "string") strings.push([path, value]);
    else if (typeof value === "function") {
      for (const args of ARGUMENTS[path] ?? ONE_NAME) {
        const passed = args.map((arg) => arg ?? undefined);
        calls.push([path, args, String(Reflect.apply(value, undefined, passed))]);
      }
    } else if (typeof value === "object" && value !== null) {
      for (const [key, child] of Object.entries(value)) visit(child, path ? `${path}.${key}` : key);
    }
  };
  visit(COPY, "");
  return { searchDebounceMs: SEARCH_DEBOUNCE_MS, strings, calls };
}

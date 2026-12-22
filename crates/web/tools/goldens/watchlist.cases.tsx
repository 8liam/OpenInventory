import { STORAGE_API } from "~/lib/storage/storage.config";
import { Route } from "~/routes/watchlist";
import type { GoldenCase, GoldenCases } from "./cases.types";
import { BROKEN, NEVER, page, type Replies, served } from "./page";

const NARROW_WIDTH = 500;
/** Both, as the table takes the difference for the width of a scrollbar. */
const WIDTHS = ["clientWidth", "offsetWidth"] as const;

function watchlistPage(watchlist: string, more: Replies = {}, query?: string): GoldenCase {
  return served(
    page(Route, "/watchlist"),
    { [STORAGE_API.watchlist]: watchlist, ...more },
    async (user, container) => {
      const search = container.querySelector("input");
      if (search && query !== undefined) await user.type(search, query);
    },
  );
}

const search = (found: string, query = "redline") =>
  watchlistPage("watchlist", { [STORAGE_API.watchlistSearch]: found }, query);

/** Every element is `NARROW_WIDTH` wide while the case runs. */
function narrow(golden: GoldenCase): GoldenCase {
  return {
    ...golden,
    api: () => {
      if (!golden.api) throw new Error("nothing to make narrow");
      const api = golden.api();
      const wide = WIDTHS.map(
        (name) => [name, Object.getOwnPropertyDescriptor(HTMLElement.prototype, name)] as const,
      );
      for (const name of WIDTHS) {
        Object.defineProperty(HTMLElement.prototype, name, {
          configurable: true,
          get: () => NARROW_WIDTH,
        });
      }
      return {
        ...api,
        restore: () => {
          for (const [name, width] of wide) {
            if (width) Object.defineProperty(HTMLElement.prototype, name, width);
          }
          api.restore();
        },
      };
    },
  };
}

export const WATCHLIST_CASES: GoldenCases = {
  // The page keeps responses, so a page that has to wait or fail comes before one that loads.
  "page loading": watchlistPage(NEVER),
  "page failed": watchlistPage(BROKEN),
  "page empty": watchlistPage("emptyWatchlist"),
  "page full": watchlistPage("watchlist"),
  "page narrow": narrow(watchlistPage("watchlist")),
  "query too short": search("found", "r"),
  searching: search(NEVER),
  "search failed": search(BROKEN),
  "nothing found": search("foundNothing"),
  "search results": search("found"),
  "removal failed": served(
    page(Route, "/watchlist"),
    { [STORAGE_API.watchlist]: "watchlist", [STORAGE_API.watchlistRemove]: BROKEN },
    async (user, container) => {
      const remove = container.querySelector("[role=gridcell] button");
      if (remove) await user.click(remove);
    },
  ),
};

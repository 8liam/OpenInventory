import type { WatchlistCatalogItem } from "~/lib/watchlist/watchlist.types";

export type WatchlistSearchProps = {
  /** Settings scope the search prices in and the add records its price under. */
  readonly currency: string;
  readonly marketplace: string;
  /** Market hash names already on the watchlist; their results show as added. */
  readonly watched: ReadonlySet<string>;
  /** Called after the server accepts an add, so the page can refetch the list. */
  readonly onAdded: (marketHashName: string) => void;
};

/** What the result area shows for the current query. */
export type WatchlistSearchState =
  | { readonly status: "idle" }
  | { readonly status: "loading" }
  | { readonly status: "error"; readonly message: string }
  | {
      readonly status: "ready";
      readonly results: readonly WatchlistCatalogItem[];
      readonly currency: string;
    };

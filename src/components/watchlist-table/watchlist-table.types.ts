import type { WatchlistEntry } from "~/lib/watchlist/watchlist.types";

export type WatchlistTableProps = {
  readonly entries: readonly WatchlistEntry[];
  /** Current settings scope; the change column only compares prices taken in the same scope. */
  readonly currency: string;
  readonly marketplace: string;
  /** Called after the server accepts a removal, so the page can refetch the list. */
  readonly onRemoved: (marketHashName: string) => void;
};

/** Price movement since an entry was added, or why it can't be shown. */
export type WatchlistChange =
  | { readonly status: "known"; readonly amount: number; readonly ratio: number | null }
  | { readonly status: "unknown"; readonly reason: string };

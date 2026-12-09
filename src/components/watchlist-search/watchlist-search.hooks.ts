import { useEffect, useState } from "react";
import { COPY } from "~/lib/copy/copy.config";
import { STORAGE_API } from "~/lib/storage/storage.config";
import { readError } from "~/lib/storage/storage.client";
import { WATCHLIST_LIMITS } from "~/lib/watchlist/watchlist.config";
import type { WatchlistSearchResponse } from "~/lib/watchlist/watchlist.types";
import { WATCHLIST_SEARCH } from "./watchlist-search.config";
import type { WatchlistSearchState } from "./watchlist-search.types";

const IDLE: WatchlistSearchState = { status: "idle" };

/**
 * Searches the market catalog for `query` once typing pauses. Search results aren't cached or
 * retried like page loads: each query is fetched once and a failure shows inline.
 */
export function useWatchlistSearch(
  query: string,
  currency: string,
  marketplace: string,
): WatchlistSearchState {
  const trimmed = query.trim();
  const searchable = trimmed.length >= WATCHLIST_LIMITS.searchMinLength;
  const [state, setState] = useState<{ key: string; value: WatchlistSearchState }>({
    key: "",
    value: IDLE,
  });
  const key = searchable ? `${trimmed}\n${currency}\n${marketplace}` : "";

  useEffect(() => {
    if (!searchable) return;
    const controller = new AbortController();
    const params = new URLSearchParams({ q: trimmed, currency, marketplace });
    const timer = setTimeout(async () => {
      try {
        const response = await fetch(`${STORAGE_API.watchlistSearch}?${params.toString()}`, {
          signal: controller.signal,
        });
        if (!response.ok) throw new Error(await readError(response));
        const data = (await response.json()) as WatchlistSearchResponse;
        setState({
          key,
          value: { status: "ready", results: data.results, currency: data.currency },
        });
      } catch (error) {
        if (controller.signal.aborted) return;
        const reason = error instanceof Error ? error.message : String(error);
        setState({ key, value: { status: "error", message: COPY.watchlist.searchFailed(reason) } });
      }
    }, WATCHLIST_SEARCH.debounceMs);
    return () => {
      clearTimeout(timer);
      controller.abort();
    };
  }, [searchable, trimmed, currency, marketplace, key]);

  if (!searchable) return IDLE;
  return state.key === key ? state.value : { status: "loading" };
}

import { Check, Plus } from "lucide-react";
import { useId, useState, type KeyboardEvent } from "react";
import { Button } from "~/components/button/button.component";
import { ItemLabel } from "~/components/item-label/item-label.component";
import { COPY } from "~/lib/copy/copy.config";
import { postJson } from "~/lib/storage/storage.client";
import { STORAGE_API } from "~/lib/storage/storage.config";
import { WATCHLIST_LIMITS } from "~/lib/watchlist/watchlist.config";
import type { WatchlistAddRequest } from "~/lib/watchlist/watchlist.types";
import { formatMoney } from "~/utils/format";
import { WATCHLIST_SEARCH } from "./watchlist-search.config";
import { useWatchlistSearch } from "./watchlist-search.hooks";
import type { WatchlistSearchProps } from "./watchlist-search.types";

const copy = COPY.watchlist;

/** Finds market items by name and adds them to the watchlist, priced in the current settings. */
export function WatchlistSearch({ currency, marketplace, watched, onAdded }: WatchlistSearchProps) {
  const [query, setQuery] = useState("");
  const [adding, setAdding] = useState<ReadonlySet<string>>(new Set());
  // Flips a result to "Added" as soon as the server accepts it, before the list refetches.
  const [justAdded, setJustAdded] = useState<ReadonlySet<string>>(new Set());
  const [addError, setAddError] = useState<string>();
  const search = useWatchlistSearch(query, currency, marketplace);

  // Any refetched list replaces the optimistic marks, so an add then a quick remove can't leave
  // "Added" stuck. Re-adding is a no-op on the server if a mark clears early.
  const [seenWatched, setSeenWatched] = useState(watched);
  if (seenWatched !== watched) {
    setSeenWatched(watched);
    setJustAdded(new Set());
  }
  const statusId = useId();

  async function add(marketHashName: string) {
    setAdding((current) => new Set(current).add(marketHashName));
    setAddError(undefined);
    try {
      const request: WatchlistAddRequest = { marketHashName, currency, marketplace };
      await postJson(STORAGE_API.watchlistAdd, request);
      setJustAdded((current) => new Set(current).add(marketHashName));
      onAdded(marketHashName);
    } catch (failure) {
      const reason = failure instanceof Error ? failure.message : String(failure);
      setAddError(copy.addFailed(marketHashName, reason));
    } finally {
      setAdding((current) => {
        const next = new Set(current);
        next.delete(marketHashName);
        return next;
      });
    }
  }

  function onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
    if (event.key === WATCHLIST_SEARCH.clearKey && query !== "") {
      event.preventDefault();
      setQuery("");
    }
  }

  const short = query.trim().length > 0 && search.status === "idle";

  return (
    <div>
      <input
        type="search"
        value={query}
        onChange={(event) => setQuery(event.target.value)}
        onKeyDown={onKeyDown}
        placeholder={copy.searchPlaceholder}
        aria-label={copy.searchLabel}
        aria-describedby={statusId}
        maxLength={WATCHLIST_LIMITS.searchMaxLength}
        className={WATCHLIST_SEARCH.inputClass}
      />
      <div id={statusId} aria-live="polite">
        {short && (
          <p className={WATCHLIST_SEARCH.noteClass}>
            {copy.searchHint(WATCHLIST_LIMITS.searchMinLength)}
          </p>
        )}
        {search.status === "loading" && (
          <p className={WATCHLIST_SEARCH.noteClass}>{copy.searching}</p>
        )}
        {search.status === "ready" && (
          <p className={search.results.length === 0 ? WATCHLIST_SEARCH.noteClass : "sr-only"}>
            {search.results.length === 0 ? copy.noResults : copy.resultCount(search.results.length)}
          </p>
        )}
      </div>
      {search.status === "error" && (
        <p role="alert" className={WATCHLIST_SEARCH.errorClass}>
          {search.message}
        </p>
      )}
      {addError && (
        <p role="alert" className={WATCHLIST_SEARCH.errorClass}>
          {addError}
        </p>
      )}
      {search.status === "ready" && search.results.length > 0 && (
        <ul aria-label={copy.resultsLabel} className={WATCHLIST_SEARCH.listClass}>
          {search.results.map((result) => {
            const name = result.marketHashName;
            const isAdded = watched.has(name) || justAdded.has(name);
            const isAdding = adding.has(name);
            return (
              <li key={name} className={WATCHLIST_SEARCH.rowClass}>
                <div className="min-w-0 flex-1">
                  <ItemLabel
                    name={name}
                    imageUrl={result.imageUrl}
                    rarityColor={result.rarityColor}
                    size={WATCHLIST_SEARCH.thumbSize}
                  />
                </div>
                <span className={WATCHLIST_SEARCH.priceClass}>
                  {result.price === null
                    ? copy.noPrice
                    : formatMoney(result.price, search.currency)}
                </span>
                {/* One button for every state, so focus stays put when it flips to "Added". */}
                <Button
                  small
                  aria-label={isAdded ? copy.addedAria(name) : copy.addAria(name)}
                  aria-disabled={isAdded || isAdding}
                  onClick={() => {
                    if (!isAdded && !isAdding) void add(name);
                  }}
                >
                  {isAdded ? (
                    <Check size={WATCHLIST_SEARCH.iconSize} aria-hidden />
                  ) : (
                    <Plus size={WATCHLIST_SEARCH.iconSize} aria-hidden />
                  )}
                  {isAdded ? copy.added : isAdding ? copy.adding : copy.add}
                </Button>
              </li>
            );
          })}
        </ul>
      )}
    </div>
  );
}

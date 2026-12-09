import { WATCHLIST_LIMITS } from "../../src/lib/watchlist/watchlist.config.ts";
import { SEARCH_TOKEN_JOINER, SEARCH_TOKEN_SEPARATOR } from "./watchlist.config.ts";
import type { WatchlistSearch } from "./watchlist.types.ts";

type IndexedName = { readonly name: string; readonly lower: string };
type Match = IndexedName & { readonly isPrefix: boolean };

function tokenize(query: string): readonly string[] {
  return query.trim().toLowerCase().split(SEARCH_TOKEN_SEPARATOR).filter(Boolean);
}

/** Prefix matches first, then shorter names, then alphabetical so ties stay stable. */
function compareMatches(a: Match, b: Match): number {
  if (a.isPrefix !== b.isPrefix) return a.isPrefix ? -1 : 1;
  if (a.name.length !== b.name.length) return a.name.length - b.name.length;
  return a.lower < b.lower ? -1 : a.lower > b.lower ? 1 : 0;
}

/**
 * Builds a case-insensitive search over `names`, lowercased once up front. A name matches
 * when it contains every whitespace-separated token of the query. Queries shorter than
 * `searchMinLength` or longer than `searchMaxLength` (after trimming) match nothing.
 */
export function createWatchlistSearch(names: readonly string[]): WatchlistSearch {
  const index: readonly IndexedName[] = names.map((name) => ({ name, lower: name.toLowerCase() }));
  return (query) => {
    const trimmed = query.trim();
    if (
      trimmed.length < WATCHLIST_LIMITS.searchMinLength ||
      trimmed.length > WATCHLIST_LIMITS.searchMaxLength
    )
      return [];
    const tokens = tokenize(trimmed);
    const phrase = tokens.join(SEARCH_TOKEN_JOINER);
    const matches: Match[] = [];
    for (const entry of index) {
      if (tokens.every((token) => entry.lower.includes(token)))
        matches.push({ ...entry, isPrefix: entry.lower.startsWith(phrase) });
    }
    return matches
      .sort(compareMatches)
      .slice(0, WATCHLIST_LIMITS.searchMaxResults)
      .map((match) => match.name);
  };
}

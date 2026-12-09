/** Splits a search query, or a name, into the tokens search matches on. */
export const SEARCH_TOKEN_SEPARATOR = /\s+/;

/** Joins tokens back into the normalized query a prefix match compares against. */
export const SEARCH_TOKEN_JOINER = " ";

export const WATCHLIST_ERRORS = {
  invalidRequest: "Invalid watchlist request",
  invalidName: "Invalid market hash name",
  queryTooLong: "Search query is too long",
  unknownItem: "That item isn't in the catalog",
  full: "The watchlist is full",
} as const;

export const WATCHLIST_LIMITS = {
  /** Most entries one watchlist holds. */
  maxEntries: 200,
  /** Shortest query the search endpoint answers; shorter returns no results. */
  searchMinLength: 2,
  /** Longest accepted query. */
  searchMaxLength: 100,
  /** Most results one search returns. */
  searchMaxResults: 20,
  /** Longest market hash name accepted on add or remove. */
  marketHashNameMaxLength: 200,
} as const;

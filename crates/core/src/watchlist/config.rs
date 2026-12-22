/// Most entries one watchlist holds.
pub const MAX_ENTRIES: usize = 200;
/// Shortest query the search endpoint answers; shorter returns no results.
pub const SEARCH_MIN_LENGTH: usize = 2;
/// Longest accepted query.
pub const SEARCH_MAX_LENGTH: usize = 100;
/// Most results one search returns.
pub const SEARCH_MAX_RESULTS: usize = 20;
/// Longest market hash name accepted on add or remove.
pub const MARKET_HASH_NAME_MAX_LENGTH: usize = 200;

/**
 * Watchlist wire contract, shared by `server/watchlist/` and the `/watchlist` page.
 * The watchlist is global (not per account): it tracks market items by market hash name,
 * owned or not, priced from the same price book as the rest of the app.
 */

/** One market item as the catalog and price book know it. */
export type WatchlistCatalogItem = {
  readonly marketHashName: string;
  readonly imageUrl: string | null;
  readonly rarityColor: string | null;
  /** Current price in the requested currency and marketplace; null when the feed has none. */
  readonly price: number | null;
};

/** The price recorded when the item was added, in the scope it was added under. */
export type WatchlistAddedPrice = {
  readonly price: number;
  readonly currency: string;
  readonly marketplace: string;
};

export type WatchlistEntry = WatchlistCatalogItem & {
  readonly addedAt: number;
  /** Null when the item had no price at the time it was added. */
  readonly addedPrice: WatchlistAddedPrice | null;
  /** Copies held across all ready accounts (inventory and storage units). */
  readonly ownedCount: number;
};

/** GET `STORAGE_API.watchlist?currency=&marketplace=` */
export type WatchlistResponse = {
  readonly entries: readonly WatchlistEntry[];
  readonly currency: string;
  /** The marketplace these prices come from; compare `addedPrice` against this, not settings. */
  readonly marketplace: string;
  readonly priceUpdatedAt: number;
};

/** GET `STORAGE_API.watchlistSearch?q=&currency=&marketplace=` */
export type WatchlistSearchResponse = {
  readonly results: readonly WatchlistCatalogItem[];
  readonly currency: string;
};

/** POST `STORAGE_API.watchlistAdd`. The server records the current price in this scope. */
export type WatchlistAddRequest = {
  readonly marketHashName: string;
  readonly currency: string;
  readonly marketplace: string;
};

/** POST `STORAGE_API.watchlistRemove` */
export type WatchlistRemoveRequest = {
  readonly marketHashName: string;
};

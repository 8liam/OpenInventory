import type {
  WatchlistCatalogItem,
  WatchlistEntry,
} from "../../src/lib/watchlist/watchlist.types.ts";
import type { WatchlistRow } from "../db/db.types.ts";
import type { WatchlistSources } from "./watchlist.types.ts";

/** One market item with its look and current price; look fields are null for names the catalog dropped. */
export function toCatalogItem(
  marketHashName: string,
  sources: WatchlistSources,
): WatchlistCatalogItem {
  const look = sources.look(marketHashName);
  return {
    marketHashName,
    imageUrl: look?.imageUrl ?? null,
    rarityColor: look?.rarityColor ?? null,
    price: sources.price(marketHashName),
  };
}

/** Copies held per market hash name. */
export function countOwned(
  items: readonly { readonly marketHashName: string | null }[],
): ReadonlyMap<string, number> {
  const counts = new Map<string, number>();
  for (const { marketHashName } of items) {
    if (marketHashName !== null) counts.set(marketHashName, (counts.get(marketHashName) ?? 0) + 1);
  }
  return counts;
}

export function buildWatchlistEntries(
  rows: readonly WatchlistRow[],
  sources: WatchlistSources,
  owned: ReadonlyMap<string, number>,
): WatchlistEntry[] {
  return rows.map((row) => ({
    ...toCatalogItem(row.marketHashName, sources),
    addedAt: row.addedAt,
    addedPrice: row.addedPrice,
    ownedCount: owned.get(row.marketHashName) ?? 0,
  }));
}

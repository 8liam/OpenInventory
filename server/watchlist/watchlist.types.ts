import type { MarketItemLook } from "../items/catalog.types.ts";

/** A parse result: the value, or the message to send back with a 400. */
export type Parsed<T> =
  | { readonly ok: true; readonly value: T }
  | { readonly ok: false; readonly error: string };

/** Finds known market hash names matching a query, best match first. */
export type WatchlistSearch = (query: string) => readonly string[];

/** What the watchlist reads from the catalog and price book to describe one item. */
export type WatchlistSources = {
  readonly look: (marketHashName: string) => MarketItemLook | undefined;
  readonly price: (marketHashName: string) => number | null;
};

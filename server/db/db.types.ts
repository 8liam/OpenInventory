import type { Account, AccountLabel } from "../../src/lib/accounts/accounts.types.ts";
import type { HistoryEvent, HistorySyncState } from "../cases/cases.types.ts";
import type { GcItem } from "../steam/steam.types.ts";
import type { WatchlistAddedPrice } from "../../src/lib/watchlist/watchlist.types.ts";

export type ValueSnapshot = {
  readonly takenAt: number;
  readonly totalValue: number;
  readonly inventoryValue: number;
  readonly storageValue: number;
  readonly itemCount: number;
};

/** A stored watchlist entry; image, rarity and current price are joined in at read time. */
export type WatchlistRow = {
  readonly marketHashName: string;
  readonly addedAt: number;
  readonly addedPrice: WatchlistAddedPrice | null;
};

export type SnapshotKey = { readonly steamId: string; readonly currency: string };

export type Database = {
  readonly getCache: (key: string, maxAgeMs: number) => string | undefined;
  /** Returns stale values too; used as a fallback when a source is down. */
  readonly getCacheStale: (key: string) => string | undefined;
  readonly setCache: (key: string, value: string) => void;
  /** Rewrites a cached value in a smaller form without making it look newly fetched. */
  readonly replaceCacheValue: (key: string, value: string) => void;
  readonly saveUnit: (
    steamId: string,
    unitId: string,
    itemCount: number,
    items: readonly GcItem[],
  ) => void;
  readonly loadUnits: (
    steamId: string,
  ) => ReadonlyMap<string, { readonly itemCount: number; readonly items: readonly GcItem[] }>;
  readonly pruneUnits: (steamId: string, keepIds: readonly string[]) => void;
  readonly clearUnits: (steamId: string) => void;
  readonly addSnapshot: (key: SnapshotKey, snapshot: ValueSnapshot) => void;
  readonly lastSnapshotAt: (key: SnapshotKey) => number | undefined;
  readonly listSnapshots: (key: SnapshotKey) => readonly ValueSnapshot[];
  /** Stores events not seen before and returns how many were new. */
  readonly saveHistoryEvents: (steamId: string, events: readonly HistoryEvent[]) => number;
  /** Bumps whenever `saveHistoryEvents` actually adds rows; lets callers invalidate derived data. */
  readonly historyVersion: () => number;
  readonly hasHistoryEvent: (steamId: string, eventId: string) => boolean;
  /** Every stored event, newest first. */
  readonly loadHistoryEvents: (steamId: string) => readonly HistoryEvent[];
  readonly loadHistorySync: (steamId: string) => HistorySyncState | undefined;
  readonly saveHistorySync: (steamId: string, state: HistorySyncState) => void;
  /** Tracked accounts, oldest first. Their rows in the other tables are keyed by the same SteamID. */
  readonly listAccounts: () => readonly Account[];
  /** Registers an account; a no-op when it is already tracked (its label is kept). */
  readonly addAccount: (steamId: string) => void;
  /** Returns false when the account isn't tracked. */
  readonly setAccountLabel: (steamId: string, label: AccountLabel | null) => boolean;
  /** Stops tracking an account. Its history stays in the database and reattaches if it is added again. */
  readonly removeAccount: (steamId: string) => void;
  /** Notes the user attached to this account's items, by item id. Notes outlive re-syncs. */
  readonly loadItemNotes: (steamId: string) => ReadonlyMap<string, string>;
  /** Stores the note, or removes it when `note` is null. */
  readonly setItemNote: (steamId: string, itemId: string, note: string | null) => void;
  /** The global watchlist, oldest first. */
  readonly listWatchlist: () => readonly WatchlistRow[];
  readonly hasWatchlistEntry: (marketHashName: string) => boolean;
  /** Adds the entry and returns true; returns false and keeps the original row when it is already listed. */
  readonly addWatchlistEntry: (
    marketHashName: string,
    addedPrice: WatchlistAddedPrice | null,
  ) => boolean;
  /** A no-op when the name isn't listed. */
  readonly removeWatchlistEntry: (marketHashName: string) => void;
  readonly countWatchlist: () => number;
  readonly close: () => void;
};

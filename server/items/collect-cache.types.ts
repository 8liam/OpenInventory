import type { PriceBook } from "../prices/prices.ts";
import type { GcItem, StorageGateway } from "../steam/steam.types.ts";
import type { Catalog } from "./catalog.types.ts";
import type { CollectedItem } from "./collect.ts";

export type NotesLoader = (steamId: string) => ReadonlyMap<string, string>;

/** What one request wants items for. */
export type CollectRequest = {
  readonly catalog: Catalog;
  readonly book: PriceBook;
  readonly loadNotes: NotesLoader;
  /** Currency and marketplace, so each price scope keeps its own entry. */
  readonly scope: string;
};

export type UnitMark = { readonly id: string; readonly name: string; readonly size: number };

/** Everything a decoded item list depends on, as it was when the list was built. */
export type CollectInputs = {
  readonly gateway: StorageGateway;
  readonly catalog: Catalog;
  readonly book: PriceBook;
  readonly revision: number;
  /** Inventory items, then each unit's items. Compared by identity. */
  readonly raws: readonly GcItem[];
  readonly units: readonly UnitMark[];
  readonly notes: ReadonlyMap<string, string>;
};

export type CollectEntry = CollectInputs & {
  readonly items: readonly CollectedItem[];
  readonly builtAt: number;
  /** When the first trade hold ends and `tradableAfter` has to become null. */
  readonly expiresAt: number;
};

export type BodyEntry = {
  readonly parts: readonly (readonly CollectedItem[])[];
  readonly currency: string;
  readonly priceUpdatedAt: number;
  readonly body: Buffer;
};

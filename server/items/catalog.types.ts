import type { ItemBase } from "../../src/lib/items/item.types.ts";
import type { Database } from "../db/db.types.ts";
import type { GcItem } from "../steam/steam.types.ts";

/** The slice of the database the catalog reads item data through. */
export type CatalogCache = Pick<
  Database,
  "getCache" | "getCacheStale" | "setCache" | "replaceCacheValue"
>;

/** A field whitelist: `true` keeps the value, a nested shape filters it. */
export type FieldShape = { readonly [field: string]: true | FieldShape };

export type NamedRecord = {
  readonly id?: string;
  readonly name: string;
  readonly def_index?: number | string;
  readonly image?: string;
  /** Highlight reel (souvenir charms only). */
  readonly video?: string;
  readonly market_hash_name?: string;
  readonly category?: { readonly name: string };
  readonly rarity?: { readonly id: string; readonly name?: string; readonly color: string } | null;
};

export type SkinRecord = NamedRecord & {
  readonly weapon?: { readonly weapon_id: number };
  readonly paint_index?: string;
  readonly stattrak?: boolean;
  readonly souvenir?: boolean;
  readonly wear?: { readonly name: string };
  readonly min_float?: number;
  readonly max_float?: number;
  readonly skin_id?: string;
};

export type CollectionRecord = {
  readonly id: string;
  readonly name: string;
  readonly contains: readonly { readonly id: string }[];
};

/** A knife or glove a case can drop (an entry of a crate's `contains_rare`). */
export type SpecialRecord = Omit<NamedRecord, "id"> & {
  readonly id: string;
  readonly paint_index?: string | null;
  /** Doppler-family phase ("Phase 1", "Ruby", ...); null for other finishes. */
  readonly phase?: string | null;
};

export type CrateRecord = NamedRecord & {
  readonly contains?: readonly { readonly id: string }[];
  readonly contains_rare?: readonly SpecialRecord[];
};

export type GraffitiRecord = NamedRecord & { readonly tint?: { readonly id: number } | null };

/** Everything a trade-up needs to know about the skin an input resolved to. */
export type SkinFacts = {
  readonly skinId: string | null;
  readonly collectionIds: readonly string[];
  /** Display names of `collectionIds`, for matching and display. */
  readonly collectionNames: readonly string[];
  readonly rarityId: string;
  readonly isStatTrak: boolean;
  readonly isSouvenir: boolean;
  /** The skin's float range; trade-ups normalise each input's float into it. */
  readonly minFloat: number;
  readonly maxFloat: number;
};

export type DescribedItem = {
  readonly view: ItemBase;
  readonly skin: SkinFacts | null;
};

/** A knife or glove outcome of a covert trade-up, resolved for a StatTrak flag and float. */
export type SpecialOutcome = {
  readonly id: string;
  readonly name: string;
  readonly marketHashName: string;
  readonly imageUrl: string | null;
  readonly minFloat: number | null;
  readonly maxFloat: number | null;
  /** The record the float resolves to; undefined when the item is unpainted (vanilla). */
  readonly wearName: string | null;
};

/** How a market item looks, for listing it without an owned copy (the watchlist). */
export type MarketItemLook = {
  readonly imageUrl: string | null;
  readonly rarityColor: string | null;
};

export type Catalog = {
  readonly describe: (item: GcItem) => DescribedItem;
  readonly skinImage: (marketHashName: string) => string | null;
  /** Image and rarity colour of a market item; undefined when the catalog doesn't know the name. */
  readonly marketItem: (marketHashName: string) => MarketItemLook | undefined;
  /** Every market hash name the catalog knows, for search. */
  readonly marketHashNames: readonly string[];
  readonly tradeUpOutputs: (
    collectionId: string,
    rarityId: string,
    isStatTrak: boolean,
  ) => readonly SkinRecord[];
  /** Knives and gloves dropped by the cases that contain this skin. */
  readonly specialsFor: (skinId: string) => readonly SpecialRecord[];
  /** The knife/glove listing for a StatTrak flag, with its wear resolved from `float`. */
  readonly resolveSpecial: (
    special: SpecialRecord,
    isStatTrak: boolean,
    averageFloat: number,
  ) => SpecialOutcome | undefined;
  readonly resolveWear: (record: SkinRecord, float: number) => SkinRecord | undefined;
};

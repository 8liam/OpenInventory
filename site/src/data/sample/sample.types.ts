import type { ITEM_TYPES, PLACES, RARITIES, UNITS } from "./sample.config";

export type PlaceId = keyof typeof PLACES;
export type UnitId = keyof typeof UNITS;
export type RarityId = keyof typeof RARITIES;
export type ItemType = (typeof ITEM_TYPES)[number];

/** Column and row in the picture sheet, src/assets/sample/items.webp. */
export type SheetCell = readonly [column: number, row: number];

export interface PicturedItem {
  weapon: string;
  skin: string;
  rarity: RarityId;
  picture: SheetCell;
}

export interface SampleItem extends PicturedItem {
  price: number;
  /** Null for items without wear, such as stickers and vanilla knives. */
  float: number | null;
  place: PlaceId;
  type: ItemType;
}

export interface TradeOutcome extends PicturedItem {
  /** From 0 to 1. */
  odds: number;
  price: number;
}

export interface StorageUnit {
  name: string;
  count: number;
  value: number;
}

export interface Slice {
  label: string;
  value: number;
  color: string;
}

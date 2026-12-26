import type { Slice, StorageUnit } from "./sample.types";

export const RARITIES = {
  milSpec: { label: "Mil-Spec", color: "#4b69ff" },
  restricted: { label: "Restricted", color: "#8847ff" },
  classified: { label: "Classified", color: "#d32ce6" },
  covert: { label: "Covert", color: "#eb4b4b" },
  gold: { label: "Gold", color: "#d4af37" },
} as const;

export const ITEM_TYPES = [
  "Knives",
  "Gloves",
  "Rifles",
  "Pistols",
  "SMGs",
  "Sniper Rifles",
  "Heavy",
  "Sticker",
] as const;

export const UNITS = {
  miscellaneous: { name: "Miscellaneous", count: 74, value: 4.02 },
  longTerm: { name: "Long-term holds", count: 181, value: 179.24 },
  tradeStock: { name: "Trade stock", count: 279, value: 147.29 },
  stickers: { name: "Sticker collection", count: 863, value: 33.61 },
} as const satisfies Record<string, StorageUnit>;

export const UNIT_CAPACITY = 1000;

export const PLACES = {
  inventory: "Inventory",
  miscellaneous: UNITS.miscellaneous.name,
  longTerm: UNITS.longTerm.name,
  tradeStock: UNITS.tradeStock.name,
  stickers: UNITS.stickers.name,
} as const;

export const ACCOUNT = {
  total: 4045.19,
  inventory: 3681.03,
  units: 364.16,
  charms: 184.3,
  items: 1675,
  inventoryItems: 278,
} as const;

export const VALUE_BY_TYPE: readonly Slice[] = [
  { label: "Knives", value: 2040.52, color: "#87bafd" },
  { label: "Rifles", value: 551.81, color: "#c97409" },
  { label: "Pistols", value: 544.65, color: "#2bd2c2" },
  { label: "Gloves", value: 489.39, color: "#d8559b" },
  { label: "Stickers", value: 168.9, color: "#b385fb" },
  { label: "SMGs", value: 156.4, color: "#f3c935" },
  { label: "Other", value: 93.52, color: "#818181" },
];

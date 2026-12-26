import { ACCOUNT } from "../../data/sample/sample.config";
import { count } from "../../utils/format/format";
import type { IconName } from "../icon/icon.types";

export const ITEMS_VIEW = {
  title: "Items",
  text: "Everything you own across inventory and storage units.",
  search: { label: "Search the sample items", placeholder: "Search items" },
  place: { label: "Location", all: "All locations" },
  type: { label: "Type", all: "All types" },
  /** The types the sample is worth filtering by. */
  types: ["Knives", "Gloves", "Rifles", "Pistols", "SMGs", "Sniper Rifles", "Sticker"],
  export: { icon: "export" satisfies IconName, label: "Export CSV" },
  columns: { item: "Item", place: "Location", type: "Type", float: "Float", price: "Price" },
  noFloat: "\u2013",
  none: "Nothing in the sample matches.",
  total: `${count(ACCOUNT.items)} rows`,
  floatDigits: 4,
} as const;

/** The footer line while a search or filter is on. */
export const foundText = (rows: number): string =>
  `${rows} ${rows === 1 ? "row" : "rows"} in this sample`;

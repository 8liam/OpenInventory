import type { IconName } from "../icon/icon.types";
import type { UnitId } from "../../data/sample/sample.types";
import { count } from "../../utils/format/format";

export const STORAGE_VIEW = {
  title: "Storage units",
  text: "Contents are copied from the Game Coordinator and cached locally.",
  action: { icon: "refresh" satisfies IconName, label: "Reload units", wideOnly: true },
  unitsLabel: "Storage units",
  columns: { item: "Item", type: "Type", float: "Float", price: "Price" },
  noFloat: "\u2013",
  floatDigits: 4,
  open: "miscellaneous" satisfies UnitId,
  rows: 9,
} as const;

export const itemsText = (items: number): string => `${count(items)} items`;

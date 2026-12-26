import { ACCOUNT, PLACES } from "../../data/sample/sample.config";
import type { UnitId } from "../../data/sample/sample.types";

export const MOVE_DEMO = {
  inventory: {
    title: PLACES.inventory,
    windowLabel: "Inventory, with sample items",
    items: ACCOUNT.inventoryItems,
    itemsLabel: "items",
  },
  units: {
    title: "Storage units",
    text: "Pick where they go",
    windowLabel: "Storage units, with sample data",
    /** The first one starts picked. */
    ids: ["tradeStock", "longTerm"] satisfies UnitId[],
  },
  /** How many of the listed items start ticked. */
  ticked: 3,
  floatDigits: 4,
  noFloat: "\u2013",
} as const;

export const moveText = {
  selected: (items: number): string => (items ? `${items} selected` : "Nothing selected"),
  allMoved: "All moved",
  moving: (item: number, items: number): string => `Moving ${item} of ${items}`,
  moved: (items: number, unit: string): string => `${items} moved to ${unit}`,
  move: (unit: string): string => `Move to ${unit}`,
  putBack: "Put them back",
} as const;

export const FLIGHT = {
  duration: 620,
  easing: "cubic-bezier(.45,0,.3,1)",
  /** How far above the higher end the picture passes, in pixels. */
  arc: 50,
  arcScale: 1.25,
  endOpacity: 0.6,
  /** The pause per item in place of the flight, for people who prefer less motion. */
  still: 250,
} as const;

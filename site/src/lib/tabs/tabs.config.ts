import type { TabDirection } from "./tabs.types";

export const TABS = {
  root: "[data-tabs]",
  tab: "[role=tab]",
  /** Things outside the tab list that open a tab, such as the app's sidebar. */
  shortcut: "[data-opens-tab]",
  shortcutOpen: "is-open",
} as const;

/** How many tabs each key moves. The arrows follow the direction of the list. */
export const ARROWS = {
  horizontal: { ArrowLeft: -1, ArrowRight: 1 },
  vertical: { ArrowUp: -1, ArrowDown: 1 },
} as const satisfies Record<TabDirection, Record<string, number>>;

import { LINKS } from "../../data/site.config";
import type { ViewTabsProps } from "../view-tabs/view-tabs.types";

export const HERO = {
  /** One entry per line on wide screens. */
  title: ["Your CS2 inventory,", "outside CS2."],
  lede: "See every CS2 skin, float and storage unit you own, what it is worth, and move items without opening the game.",
  download: "Download",
  github: { label: "GitHub", href: LINKS.repo },
  platforms: ["macOS 13+", "Windows x64", "Linux x64"],
  windowLabel: "OpenInventory with a sample account",
  itemRows: 11,
} as const;

export const HERO_TABS = {
  group: "hero",
  label: "Pick a view of the app",
  tabs: [
    { view: "dashboard", label: "Dashboard", icon: "dashboard" },
    { view: "items", label: "Items", icon: "items" },
    { view: "storage", label: "Storage", icon: "storage" },
    { view: "cases", label: "Cases", icon: "cases" },
    { view: "tradeup", label: "Trade-up", icon: "tradeup" },
  ],
} as const satisfies ViewTabsProps;

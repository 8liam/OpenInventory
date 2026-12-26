import type { SidebarEntry } from "./app-sidebar.types";

export const APP_SIDEBAR = {
  entries: [
    { icon: "dashboard", label: "Dashboard", view: "dashboard" },
    { icon: "items", label: "Items", view: "items" },
    { icon: "storage", label: "Storage", view: "storage" },
    { icon: "cases", label: "Cases", view: "cases" },
    { icon: "terminals", label: "Terminals" },
    { icon: "tradeup", label: "Trade-up", view: "tradeup" },
    { icon: "watch", label: "Watchlist" },
    { icon: "settings", label: "Settings" },
  ] satisfies SidebarEntry[] as SidebarEntry[],
  account: "Sample account",
  status: "Connected",
};

/** Every route and tab as it opens, in every theme and width. */
import { ACCOUNTS } from "../../parity.config.ts";
import { BASE_THEME } from "../shots.config.ts";
import type { ShotState } from "../shots.types.ts";

const { main, trade } = ACCOUNTS;

const ROUTES: readonly ShotState[] = [
  { name: "dashboard", path: "/" },
  { name: "items-list", path: "/items" },
  { name: "items-grid", path: "/items", view: "grid" },
  { name: "storage-list", path: "/storage" },
  { name: "storage-grid", path: "/storage", view: "grid" },
  { name: "cases", path: "/cases" },
  { name: "terminals", path: "/terminals" },
  { name: "tradeup", path: "/tradeup" },
  { name: "tradeup-finder", path: "/tradeup?view=finder" },
  { name: "watchlist", path: "/watchlist" },
  { name: "settings-appearance", path: "/settings" },
  { name: "settings-items", path: "/settings?tab=items" },
  { name: "settings-pricing", path: "/settings?tab=pricing" },
  { name: "settings-accounts", path: "/settings?tab=accounts" },
  { name: "settings-data", path: "/settings?tab=data" },
];

/** Pages longer than a screen, once more in a viewport that shows all of them. */
const FULL = [
  "dashboard",
  "items-grid",
  "cases",
  "tradeup",
  "tradeup-finder",
  "settings-appearance",
];

const full = ROUTES.filter(({ name }) => FULL.includes(name)).map((state): ShotState => ({
  ...state,
  name: `${state.name}-full`,
  full: true,
  themes: [BASE_THEME],
}));

/** The same routes seen through another account or price source, where the page differs. */
const SCOPES = (
  [
    { name: "dashboard-all", path: "/", account: "all" },
    { name: "items-all", path: "/items", account: "all" },
    { name: "items-grid-all", path: "/items", account: "all", view: "grid" },
    { name: "storage-all", path: "/storage", account: "all" },
    { name: "cases-all", path: "/cases", account: "all" },
    { name: "dashboard-trade", path: "/", account: trade },
    { name: "cases-syncing", path: "/cases", account: trade },
    {
      name: "items-euro",
      path: "/items",
      account: main,
      settings: { currency: "EUR", marketplace: "csfloat" },
    },
    {
      name: "watchlist-euro",
      path: "/watchlist",
      settings: { currency: "EUR", marketplace: "csfloat" },
    },
  ] as const satisfies readonly ShotState[]
).map((state): ShotState => ({ ...state, themes: [BASE_THEME, "dark"] }));

export const ROUTE_STATES: readonly ShotState[] = [...ROUTES, ...full, ...SCOPES];

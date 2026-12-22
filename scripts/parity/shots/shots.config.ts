/** Viewports, themes and timings of the screenshot tool. */
import { join } from "node:path";
import { PATHS } from "../parity.config.ts";

/** Playwright is installed for the landing site; the app itself has no browser dependency. */
export const PLAYWRIGHT_HOME = join(PATHS.root, "site/package.json");

/** The full browser: on this macOS the smaller headless shell never finishes a screenshot. */
export const BROWSER_CHANNEL = "chromium";
export const BROWSER_ARGS = [
  // Text and images must rasterise the same way on every run.
  "--force-color-profile=srgb",
  "--font-render-hinting=none",
  "--disable-lcd-text",
  "--disable-partial-raster",
  "--disable-skia-runtime-opts",
] as const;

export const WIDTHS = [1440, 1024, 390] as const;
export type Width = (typeof WIDTHS)[number];
export const HEIGHTS = { 1440: 900, 1024: 768, 390: 844 } as const satisfies Record<Width, number>;
/** For pages that scroll: tall enough to show all of them at once. */
export const FULL_HEIGHTS = { 1440: 2400, 1024: 3200, 390: 5200 } as const satisfies Record<
  Width,
  number
>;

/** What the app stores for a theme. The first one is the base the others' DOM is compared with. */
export const THEMES = {
  light: { colorScheme: "light", palette: "default" },
  dark: { colorScheme: "dark", palette: "default" },
  "nord-dark": { colorScheme: "dark", palette: "nord" },
  "solarized-light": { colorScheme: "light", palette: "solarized" },
} as const;
export type Theme = keyof typeof THEMES;
export const BASE_THEME = "light" satisfies Theme;
export const ALL_THEMES = Object.keys(THEMES) as readonly Theme[];

/** The app's localStorage keys and the settings every state starts from. */
export const STORAGE_KEYS = {
  settings: "openinventory:settings",
  itemView: "openinventory.itemView",
  account: "openinventory:selected-account",
  rules: "openinventory:organiser-rules",
} as const;
export const BASE_SETTINGS = {
  currency: "USD",
  marketplace: "buff163",
  defaultSort: "price",
  floatThreshold: "3",
} as const;

export const SETTLE = { quietMs: 150, timeoutMs: 15_000 } as const;
export const ACTION_TIMEOUT_MS = 10_000;
/** Pages open at once. Low on purpose: this runs on someone's own machine. */
export const DEFAULT_WORKERS = 3;

export const MANIFEST_FILE = "manifest.json";

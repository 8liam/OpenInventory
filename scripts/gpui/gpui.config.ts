/** What the GPUI picture and measuring tools share. */
import { BROWSER_ARGS } from "../parity/shots/shots.config.ts";
import type { Page } from "./playwright.types.ts";

/**
 * GPUI draws with WebGPU or WebGL 2. CI has no graphics card, so WebGL runs on the processor
 * there, which also makes every run draw the same pixels.
 */
export const GPU_ARGS = [
  ...BROWSER_ARGS,
  "--use-angle=swiftshader",
  "--enable-unsafe-swiftshader",
  "--ignore-gpu-blocklist",
] as const;

export const IMAGE_PATH = "/api/image";
export const DASHBOARD_PATH = "/api/dashboard";
/** The performance mark the app sets once the user's data is on screen. */
export const FIRST_PICTURE_MARK = "openinventory:first-picture";
/** Software rendering of a tall window takes its time. */
export const PATIENCE_MS = 60_000;
export const POLL_MS = 50;
/** A picture counts once this many captures in a row are the same. */
export const STABLE = { gapMs: 400, repeats: 3, maxCaptures: 40 } as const;

type Point = { readonly x: number; readonly y: number };
type Target = {
  /** Finds the place in the React app, which is where the same place has to be in ours. */
  readonly find: (page: Page) => Promise<Point>;
  readonly act: "click" | "hover";
};

const center = async (locator: ReturnType<Page["getByRole"]>): Promise<Point> => {
  const box = await locator.first().boundingBox();
  if (!box) throw new Error("The React app does not show the target");
  return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
};
const button = (name: string) => (page: Page) =>
  center(page.getByRole("button", { name, exact: true }));

/** What the states that need a hand do, by name. A canvas has nothing to look up. */
export const TARGETS: Readonly<Record<string, Target>> = {
  "dashboard-range": { find: button("1M"), act: "click" },
  "dashboard-series": { find: button("Storage units"), act: "click" },
  "dashboard-breakdown-wear": {
    find: (page) => center(page.getByText("Wear", { exact: true })),
    act: "click",
  },
  "dashboard-chart-hover": {
    find: (page) => center(page.getByRole("img", { name: "Value over time" })),
    act: "hover",
  },
};

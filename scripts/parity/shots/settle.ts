import type { Page } from "./playwright.types.ts";
import { SETTLE } from "./shots.config.ts";
import type { ApiOverride } from "./shots.types.ts";

export const EVENT_STREAM = "/api/events";
/** Requests each page is waiting for: scripts and images as well as the API. */
const running = new WeakMap<Page, Set<unknown>>();

/** Counts the page's requests from here on, leaving out the ones that never end. */
export function trackRequests(page: Page, overrides: readonly ApiOverride[]): void {
  const requests = new Set<unknown>();
  running.set(page, requests);
  page.on("request", (request) => {
    const { pathname } = new URL(request.url());
    const hangs = overrides.some(({ path, answer }) => answer === "hang" && path.test(pathname));
    if (pathname !== EVENT_STREAM && !hangs) requests.add(request);
  });
  page.on("requestfinished", (request) => requests.delete(request));
  page.on("requestfailed", (request) => requests.delete(request));
}

/** Waits until no request runs and the page has stopped changing. */
export async function settle(page: Page): Promise<void> {
  const requests = running.get(page);
  const deadline = performance.now() + SETTLE.timeoutMs;
  for (;;) {
    await page.evaluate(
      // `parity` is put on the window by page/init.js.
      (options) =>
        (
          globalThis as unknown as { parity: { settled: (options: unknown) => Promise<void> } }
        ).parity.settled(options),
      SETTLE,
    );
    if (!requests?.size) return;
    if (performance.now() > deadline) throw new Error(`${requests.size} requests never finished`);
  }
}

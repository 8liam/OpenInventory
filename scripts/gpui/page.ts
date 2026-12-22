/** Opens the app in a clean browser context and waits for its canvas to hold still. */
import { createRequire } from "node:module";
import { setTimeout as sleep } from "node:timers/promises";
import { ACCOUNTS, CLOCK_MS, LOCALE, TIME_ZONE } from "../parity/parity.config.ts";
import { answerExternal } from "../parity/shots/browser.ts";
import {
  BASE_SETTINGS,
  BROWSER_CHANNEL,
  PLAYWRIGHT_HOME,
  STORAGE_KEYS,
  THEMES,
} from "../parity/shots/shots.config.ts";
import type { Theme } from "../parity/shots/shots.config.ts";
import {
  DASHBOARD_PATH,
  FIRST_PICTURE_MARK,
  GPU_ARGS,
  IMAGE_PATH,
  PATIENCE_MS,
  POLL_MS,
  STABLE,
} from "./gpui.config.ts";
import type { Browser, BrowserContext, Page, Playwright, Route } from "./playwright.types.ts";

export async function launch(): Promise<Browser> {
  const { chromium } = createRequire(PLAYWRIGHT_HOME)("playwright") as Playwright;
  return chromium.launch({ channel: BROWSER_CHANNEL, args: GPU_ARGS });
}

export type Opened = {
  readonly page: Page;
  readonly context: BrowserContext;
  readonly console: readonly string[];
  readonly quiet: () => boolean;
};

type Options = {
  readonly url: string;
  readonly width: number;
  readonly height: number;
  readonly theme: Theme;
  readonly account?: string | undefined;
  /** The data never comes, for the skeletons. */
  readonly hang?: boolean;
  readonly touch?: boolean;
  readonly scale?: number;
};

/** Runs in the page. Only the date is fixed: GPUI measures time with `performance.now()`. */
function initPage({ now, storage }: { now: number; storage: Record<string, string> }): void {
  const scope = globalThis as unknown as {
    Date: DateConstructor;
    localStorage: { setItem(key: string, value: string): void };
  };
  const RealDate = scope.Date;
  scope.Date = new Proxy(RealDate, {
    construct: (target, given: unknown[]) =>
      Reflect.construct(target, given.length === 0 ? [now] : given) as Date,
    get: (target, name) => (name === "now" ? () => now : Reflect.get(target, name)),
  });
  for (const [key, value] of Object.entries(storage)) scope.localStorage.setItem(key, value);
}

/**
 * Runs in the page. Chrome's emulated pixel density does not reach `devicePixelContentBoxSize`,
 * which stays in CSS pixels, so GPUI would lay the page out at half its width. Without it GPUI
 * sizes the canvas the way it does in Safari.
 */
function hidePixelBox(): void {
  const { ResizeObserverEntry } = globalThis as unknown as {
    ResizeObserverEntry: { prototype: object };
  };
  Reflect.deleteProperty(ResizeObserverEntry.prototype, "devicePixelContentBoxSize");
}

/** The same made-up picture the React app gets from the picture's own host. */
export function answerImage(route: Route): Promise<void> {
  const original = new URL(route.request().url()).searchParams.get("url") ?? "";
  return answerExternal({
    request: () => ({ url: () => original, resourceType: () => "image" }),
    fulfill: (response) => route.fulfill(response),
    continue: () => route.continue(),
    abort: () => route.abort(),
  });
}

export async function open(browser: Browser, options: Options): Promise<Opened> {
  const { width, height, theme } = options;
  const context = await browser.newContext({
    viewport: { width, height },
    deviceScaleFactor: options.scale ?? 1,
    locale: LOCALE,
    timezoneId: TIME_ZONE,
    reducedMotion: "reduce",
    colorScheme: THEMES[theme].colorScheme,
    ...(options.touch ? { hasTouch: true, isMobile: true } : {}),
  });
  const page = await context.newPage();
  page.setDefaultTimeout(PATIENCE_MS);
  const lines: string[] = [];
  page.on("pageerror", (error) => lines.push(`error: ${error.message}`));
  page.on("console", (message) => lines.push(`${message.type()}: ${message.text()}`));
  const running = new Set<unknown>();
  page.on("request", (request) => {
    if (request.url().includes(IMAGE_PATH)) running.add(request);
  });
  page.on("requestfinished", (request) => running.delete(request));
  page.on("requestfailed", (request) => running.delete(request));
  await page.addInitScript(initPage, {
    now: CLOCK_MS,
    storage: {
      [STORAGE_KEYS.settings]: JSON.stringify({ ...BASE_SETTINGS, ...THEMES[theme] }),
      [STORAGE_KEYS.account]: options.account ?? ACCOUNTS.main,
    },
  });
  if (options.scale) await page.addInitScript(hidePixelBox, undefined);
  await page.route((url) => url.pathname === IMAGE_PATH, answerImage);
  if (options.hang)
    await page.route(
      (url) => url.pathname === DASHBOARD_PATH,
      () => undefined,
    );
  await page.goto(options.url);
  await (options.hang ? anyPicture(page) : firstPicture(page));
  return { page, context, console: lines, quiet: () => running.size === 0 };
}

/**
 * Asks from here, not with `waitForFunction`: that one evaluates inside the page, which the
 * server's Content-Security-Policy refuses, and the policy is part of what these runs test.
 */
export async function until(what: string, holds: () => Promise<boolean>): Promise<void> {
  const deadline = performance.now() + PATIENCE_MS;
  while (!(await holds())) {
    if (performance.now() > deadline) throw new Error(`Waited ${PATIENCE_MS} ms for ${what}`);
    await sleep(POLL_MS);
  }
}

export const firstPicture = (page: Page): Promise<void> =>
  until("the first picture", () =>
    page.evaluate((mark) => performance.getEntriesByName(mark).length > 0, FIRST_PICTURE_MARK),
  );

/** Without data there is no first picture to wait for, so this looks for anything on the canvas. */
async function anyPicture(page: Page): Promise<void> {
  const showCanvas = (visibility: string) =>
    page.evaluate(
      `(() => {
        const canvas = document.querySelector("canvas");
        if (canvas) canvas.style.visibility = ${JSON.stringify(visibility)};
        return canvas !== null;
      })()`,
    ) as Promise<boolean>;
  await until("a canvas", () => showCanvas("hidden"));
  const empty = await page.screenshot({ scale: "css" });
  await showCanvas("visible");
  await until(
    "something on the canvas",
    async () => !(await page.screenshot({ scale: "css" })).equals(empty),
  );
}

/** Repeats the capture until nothing moves and every picture is in. */
export async function capture({ page, quiet }: Opened): Promise<Buffer> {
  let previous = await page.screenshot({ scale: "css" });
  let same = 1;
  for (let count = 1; count < STABLE.maxCaptures; count++) {
    await sleep(STABLE.gapMs);
    const next = await page.screenshot({ scale: "css" });
    same = next.equals(previous) && quiet() ? same + 1 : 1;
    if (same >= STABLE.repeats) return next;
    previous = next;
  }
  throw new Error(`The page still changes after ${STABLE.maxCaptures} captures`);
}

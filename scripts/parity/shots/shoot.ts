/** Takes one shot: opens the page in a clean browser context, reaches the state, captures it. */
import { mkdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { ACCOUNTS, CLOCK_MS, LOCALE, TIME_ZONE } from "../parity.config.ts";
import { answerExternal } from "./browser.ts";
import { domText } from "./dom.ts";
import type { ImageTool } from "./image.ts";
import type { Browser, Page } from "./playwright.types.ts";
import { dumpDom } from "./page/dump.js";
import { initPage } from "./page/init.js";
import { EVENT_STREAM, settle, trackRequests } from "./settle.ts";
import {
  ACTION_TIMEOUT_MS,
  BASE_SETTINGS,
  FULL_HEIGHTS,
  HEIGHTS,
  STABLE,
  STORAGE_KEYS,
  THEMES,
} from "./shots.config.ts";
import type { ApiOverride, DomDump, Shot } from "./shots.types.ts";

export const shotName = ({ state, width, theme }: Shot) => `${state.name}.${width}.${theme}`;

function storageFor({ state, theme }: Shot): Record<string, string> {
  const settings = { ...BASE_SETTINGS, ...THEMES[theme], ...state.settings };
  return {
    [STORAGE_KEYS.settings]: JSON.stringify(settings),
    [STORAGE_KEYS.itemView]: state.view ?? "list",
    [STORAGE_KEYS.account]: state.account ?? ACCOUNTS.main,
    ...(state.rules
      ? { [`${STORAGE_KEYS.rules}:${ACCOUNTS.main}`]: JSON.stringify(state.rules) }
      : {}),
  };
}

async function override(page: Page, { path, answer }: ApiOverride): Promise<void> {
  await page.route(
    (url) => path.test(url.pathname),
    (route) => {
      if (answer === "hang") return;
      if (answer !== "fail") return route.fulfill(answer);
      return route.fulfill({
        status: 500,
        contentType: "application/json",
        body: JSON.stringify({ error: "Internal error" }),
      });
    },
  );
}

async function capture(page: Page) {
  const dom = await page.evaluate(dumpDom, null);
  const png = await page.screenshot({ animations: "disabled", caret: "hide", scale: "css" });
  return { dom, text: domText(dom.nodes), png };
}

/** Repeats the capture until nothing moves, which also catches changes the page makes late. */
async function captureStable(page: Page): Promise<Awaited<ReturnType<typeof capture>>> {
  let previous = await capture(page);
  for (let count = 1; count < STABLE.maxCaptures; count++) {
    await sleep(STABLE.gapMs);
    const next = await capture(page);
    if (next.text === previous.text && next.png.equals(previous.png)) return next;
    previous = next;
  }
  throw new Error(`The page still changes after ${STABLE.maxCaptures} captures`);
}

export async function takeShot(
  browser: Browser,
  images: ImageTool,
  baseUrl: string,
  shot: Shot,
  outDir: string,
): Promise<DomDump> {
  const { state, width, theme } = shot;
  const context = await browser.newContext({
    viewport: { width, height: (state.full ? FULL_HEIGHTS : HEIGHTS)[width] },
    deviceScaleFactor: 1,
    locale: LOCALE,
    timezoneId: TIME_ZONE,
    reducedMotion: "reduce",
    colorScheme: THEMES[theme].colorScheme,
  });
  try {
    const page = await context.newPage();
    page.setDefaultTimeout(ACTION_TIMEOUT_MS);
    const errors: string[] = [];
    page.on("pageerror", (error) => errors.push(error.message));
    trackRequests(page, state.api ?? []);
    await page.clock.setFixedTime(CLOCK_MS);
    await page.addInitScript(initPage, {
      stream: state.stream ?? "live",
      expectsStream:
        state.stream !== "down" && !state.api?.some(({ path }) => path.test(EVENT_STREAM)),
      storage: storageFor(shot),
    });
    const { host } = new URL(baseUrl);
    await page.route((url) => url.host !== host && url.protocol.startsWith("http"), answerExternal);
    for (const entry of state.api ?? []) await override(page, entry);
    await page.goto(`${baseUrl}${state.path}`);
    await settle(page);
    if (state.prepare) {
      await state.prepare(page, width);
      if (state.shows) await page.getByRole(state.shows).first().waitFor();
      await settle(page);
    }
    const { dom, text, png } = await captureStable(page);
    if (errors.length > 0) throw new Error(`The page threw: ${errors.join("; ")}`);
    await mkdir(outDir, { recursive: true });
    await writeFile(join(outDir, `${shotName(shot)}.webp`), await images.toWebp(png));
    await writeFile(join(outDir, `${shotName(shot)}.json`), text);
    return dom;
  } finally {
    await context.close();
  }
}

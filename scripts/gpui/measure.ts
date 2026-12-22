/**
 * How long each app takes from the start of the page load to the first picture with the user's
 * data in it.
 *
 *   node scripts/gpui/measure.ts --server "<command>" --web-dir <dist> [--runs 9]
 *
 * Both are served by the same server, to the same Chrome, with an empty cache.
 */
import { resolve } from "node:path";
import { parseArgs } from "node:util";
import { ACCOUNTS, PATHS } from "../parity/parity.config.ts";
import { startServer } from "../parity/server.ts";
import { BASE_SETTINGS, STORAGE_KEYS, THEMES } from "../parity/shots/shots.config.ts";
import { FIRST_PICTURE_MARK, IMAGE_PATH, PATIENCE_MS } from "./gpui.config.ts";
import { answerImage, firstPicture, launch } from "./page.ts";
import type { Browser, Route } from "./playwright.types.ts";

const { values } = parseArgs({
  options: {
    server: { type: "string" },
    "web-dir": { type: "string" },
    runs: { type: "string", default: "9" },
  },
});
if (!values.server || !values["web-dir"]) throw new Error("--server and --web-dir are required");
const runs = Number(values.runs);
/** Part of the main account's total, which only the loaded page shows. */
const LOADED_TEXT = "244,190";

const DEVICES = {
  desktop: { width: 1440, height: 900, slowdown: 1, network: undefined },
  /** Lighthouse's phone: a processor four times slower on a slow 4G connection. */
  phone: {
    width: 390,
    height: 844,
    slowdown: 4,
    network: { latency: 150, downloadThroughput: 204_800, uploadThroughput: 93_750 },
  },
} as const;
type Device = (typeof DEVICES)[keyof typeof DEVICES];

/** Runs in the page: marks the frame after React has put the total into it. */
function watchForData({ mark, text }: { mark: string; text: string }): void {
  const scope = globalThis as unknown as {
    document: { body: { textContent: string } | null };
    requestAnimationFrame(callback: () => void): void;
  };
  const look = () => {
    const shown = scope.document.body?.textContent.includes(text) ?? false;
    scope.requestAnimationFrame(shown ? () => performance.mark(mark) : look);
  };
  look();
}

function storeSettings(storage: Record<string, string>): void {
  const scope = globalThis as unknown as {
    localStorage: { setItem(key: string, value: string): void };
  };
  for (const [key, value] of Object.entries(storage)) scope.localStorage.setItem(key, value);
}

type Load = { readonly ms: number; readonly kilobytes: number };

async function load(browser: Browser, url: string, device: Device, isOurs: boolean): Promise<Load> {
  const { width, height } = device;
  const context = await browser.newContext({ viewport: { width, height } });
  try {
    const page = await context.newPage();
    page.setDefaultTimeout(PATIENCE_MS);
    const tools = await context.newCDPSession(page);
    await tools.send("Emulation.setCPUThrottlingRate", { rate: device.slowdown });
    if (device.network)
      await tools.send("Network.emulateNetworkConditions", { offline: false, ...device.network });
    await page.addInitScript(storeSettings, {
      [STORAGE_KEYS.settings]: JSON.stringify({ ...BASE_SETTINGS, ...THEMES.dark }),
      [STORAGE_KEYS.account]: ACCOUNTS.main,
    });
    // React's own text can be looked for; a canvas has none, so our app sets the mark itself.
    if (!isOurs)
      await page.addInitScript(watchForData, { mark: FIRST_PICTURE_MARK, text: LOADED_TEXT });
    const { host } = new URL(url);
    await page.route((asked) => asked.pathname === IMAGE_PATH, answerImage);
    await page.route(
      (asked) => asked.host !== host && asked.protocol.startsWith("http"),
      (route: Route) => route.abort(),
    );
    await page.goto(url);
    await firstPicture(page);
    return await page.evaluate(
      `({
        ms: performance.getEntriesByName(${JSON.stringify(FIRST_PICTURE_MARK)})[0].startTime,
        kilobytes: performance.getEntriesByType("resource")
          .reduce((sum, entry) => sum + entry.transferSize, 0) / 1024,
      })`,
    );
  } finally {
    await context.close();
  }
}

const command = values.server.split(" ");
const apps = { React: PATHS.webDir, GPUI: resolve(values["web-dir"]) } as const;
const browser = await launch();
console.log(`Chrome ${browser.version()}, ${runs} loads each, WebGL on the processor\n`);
console.log("| App | Device | Median | Fastest | Slowest | Fetched |");
console.log("| --- | --- | ---: | ---: | ---: | ---: |");
for (const [name, device] of Object.entries(DEVICES))
  for (const [app, webDir] of Object.entries(apps)) {
    const server = await startServer({ scenario: "main", webDir, command });
    const loads: Load[] = [];
    try {
      // The first load also fills the server's own caches, so it does not count.
      for (let run = 0; run <= runs; run++) {
        const result = await load(browser, server.baseUrl, device, app === "GPUI");
        if (run > 0) loads.push(result);
      }
    } finally {
      await server.stop();
    }
    const times = loads.map(({ ms }) => Math.round(ms)).sort((a, b) => a - b);
    const kilobytes = Math.round(loads[0]?.kilobytes ?? 0);
    console.log(
      `| ${app} | ${name} | ${times[Math.floor(times.length / 2)]} ms | ${times[0]} ms | ${times.at(-1)} ms | ${kilobytes} KB |`,
    );
  }
await browser.close();

/**
 * What a phone's browser can do with the canvas: scroll it with a finger, tap in it, and get it
 * back after the graphics context is lost. Also records what the canvas does not give a browser:
 * text to read out, select or copy.
 *
 *   node scripts/gpui/phone.ts --out <dir> --server "<command>" --web-dir <dist>
 *
 * Emulated touch in desktop Chrome, so it says nothing about Safari or about how it feels.
 */
import { mkdir, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { parseArgs } from "node:util";
import { startServer } from "../parity/server.ts";
import { capture, firstPicture, launch, open, until } from "./page.ts";
import type { DevTools } from "./playwright.types.ts";

const { values } = parseArgs({
  options: {
    out: { type: "string" },
    server: { type: "string" },
    "web-dir": { type: "string" },
  },
});
if (!values.out || !values.server || !values["web-dir"])
  throw new Error("--out, --server and --web-dir are required");
const outDir = resolve(values.out);
await mkdir(outDir, { recursive: true });

const SIZE = { width: 390, height: 844 } as const;
const HEADER = { x: 0, y: 0, width: 390, height: 48 } as const;
const PAGE = { x: 0, y: 200, width: 390, height: 500 } as const;
const SWITCHER = { x: 356, y: 28 } as const;
const SECOND_TAB = { x: 73, y: 820 } as const;
/** `SHORTEST_RUN_MS` in crates/ui/src/platform/web/graphics.rs, and some more. */
const RELOAD_AFTER_MS = 11_000;
const FINGER = { from: 600, to: 250, steps: 12, stepMs: 16 } as const;

const results: Record<string, unknown> = {};
const mustHold: string[] = [];
const check = (name: string, holds: boolean) => {
  results[name] = holds;
  if (!holds) mustHold.push(name);
};

const server = await startServer({
  scenario: "main",
  webDir: resolve(values["web-dir"]),
  command: values.server.split(" "),
});
const browser = await launch();
const opened = await open(browser, {
  url: server.baseUrl,
  ...SIZE,
  theme: "dark",
  touch: true,
  scale: 2,
});
const { page, context } = opened;

const shot = async (name: string) => {
  const png = await capture(opened);
  await writeFile(join(outDir, `phone-${name}.png`), png);
  return png;
};
const part = (clip: typeof HEADER | typeof PAGE) => page.screenshot({ clip, scale: "css" });

async function swipe(tools: DevTools): Promise<void> {
  const touch = (type: string, y?: number) =>
    tools.send("Input.dispatchTouchEvent", {
      type,
      touchPoints: y === undefined ? [] : [{ x: SIZE.width / 2, y }],
    });
  await touch("touchStart", FINGER.from);
  for (let step = 1; step <= FINGER.steps; step++) {
    await touch("touchMove", FINGER.from + ((FINGER.to - FINGER.from) * step) / FINGER.steps);
    await sleep(FINGER.stepMs);
  }
  await touch("touchEnd");
}

try {
  const start = await shot("start");
  const tools = await context.newCDPSession(page);
  const [header, content] = [await part(HEADER), await part(PAGE)];
  await swipe(tools);
  await shot("scrolled");
  check("a finger scrolls the page", !(await part(PAGE)).equals(content));
  check("the header stays where it is", (await part(HEADER)).equals(header));

  await page.touchscreen.tap(SWITCHER.x, SWITCHER.y);
  const list = await shot("switcher");
  await page.touchscreen.tap(SIZE.width / 2, 700);
  const closed = await shot("switcher-closed");
  check("a tap opens the account list and a tap beside it closes it", !list.equals(closed));

  await page.touchscreen.tap(SECOND_TAB.x, SECOND_TAB.y);
  const other = await shot("second-tab");
  check("a tap on a tab opens it", !other.equals(closed));
  await page.touchscreen.tap(24, SECOND_TAB.y);
  check("the first tab brings the Dashboard back", (await shot("back")).equals(start));

  await tools.send("Input.synthesizePinchGesture", { x: 195, y: 400, scaleFactor: 2 });
  results["zoom after a pinch"] = await page.evaluate("visualViewport.scale");
  results["what a screen reader gets"] = await page.locator("body").ariaSnapshot();
  results["what select all selects"] = await page.evaluate(
    "(document.execCommand('selectAll'), String(getSelection()))",
  );
  results["elements in the page"] = await page.evaluate(
    "[...document.body.querySelectorAll('*')].map((element) => element.tagName)",
  );

  // The app does not start again for a page that loses its graphics right after it opened.
  await until("the page to be old enough", () =>
    page.evaluate((ms) => performance.now() > ms, RELOAD_AFTER_MS),
  );
  const lost = await page.evaluate(`(() => {
    const canvas = document.querySelector("canvas");
    const context = canvas.getContext("webgl2");
    globalThis.lossOfContext = context?.getExtension("WEBGL_lose_context");
    globalThis.lossOfContext?.loseContext();
    return Boolean(globalThis.lossOfContext);
  })()`);
  results["the graphics context could be taken away"] = lost;
  if (lost) {
    // The reloaded page is a new one, without what this script left behind.
    await until("the reload", () => page.evaluate("!('lossOfContext' in globalThis)"));
    await firstPicture(page);
    check(
      "the page comes back after it loses its graphics",
      (await shot("restored")).equals(start),
    );
  }
} finally {
  results["console"] = [...new Set(opened.console)];
  await writeFile(join(outDir, "phone.json"), `${JSON.stringify(results, null, 2)}\n`);
  console.log(JSON.stringify(results, null, 2));
  await browser.close();
  await server.stop();
}
if (mustHold.length > 0) throw new Error(`Failed on a phone: ${mustHold.join("; ")}`);

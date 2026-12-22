/**
 * Pictures of every Dashboard state, from the React app and from the GPUI one, next to each other.
 *
 *   node scripts/gpui/shots.ts --out <dir> --server "<command>" --web-dir <dist> [--only <name,name>]
 *
 * A name is a state (`dashboard`) or one picture of it (`dashboard.390.dark`).
 * `<state>.<width>.<theme>.png` is ours, `.side.png` has React on its left, and `report.md` says
 * how many pixels differ. `--alone` leaves React out.
 */
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { PATHS } from "../parity/parity.config.ts";
import { startServer } from "../parity/server.ts";
import { launchBrowser } from "../parity/shots/browser.ts";
import { openImageTool } from "../parity/shots/image.ts";
import { shotName, takeShot } from "../parity/shots/shoot.ts";
import { FULL_HEIGHTS, HEIGHTS, WIDTHS } from "../parity/shots/shots.config.ts";
import type { Theme } from "../parity/shots/shots.config.ts";
import type { Shot, ShotState } from "../parity/shots/shots.types.ts";
import { STATES } from "../parity/shots/states/index.ts";
import { TARGETS } from "./gpui.config.ts";
import { capture, launch, open } from "./page.ts";
import type { Browser as OurBrowser, Page } from "./playwright.types.ts";

const { values } = parseArgs({
  options: {
    out: { type: "string" },
    server: { type: "string" },
    "web-dir": { type: "string" },
    only: { type: "string" },
    alone: { type: "boolean", default: false },
  },
});
if (!values.out || !values.server || !values["web-dir"])
  throw new Error("--out, --server and --web-dir are required");
const outDir = resolve(values.out);
const webDir = resolve(values["web-dir"]);
const command = values.server.split(" ");
const referenceDir = join(outDir, "reference");

const only = values.only?.split(",");
const BOTH: readonly Theme[] = ["light", "dark"];
const EVERY_PALETTE = "dashboard";
const DEFAULT_SCENARIO = "main";
const scenarioOf = (state: ShotState) => state.scenario ?? DEFAULT_SCENARIO;

const shotsOf = (state: ShotState): Shot[] =>
  (state.widths ?? WIDTHS).flatMap((width) =>
    (state.themes ?? BOTH)
      .concat(state.name === EVERY_PALETTE ? ["nord-dark", "solarized-light"] : [])
      .map((theme) => ({ state, width, theme }))
      .filter((shot) => !only || only.includes(state.name) || only.includes(shotName(shot))),
  );
const heightOf = ({ state, width }: Shot) => (state.full ? FULL_HEIGHTS : HEIGHTS)[width];

const states = STATES.filter(
  (state) => (only !== undefined || state.name.includes("dashboard")) && shotsOf(state).length > 0,
);
if (states.length === 0) throw new Error("No state matches");

const parityBrowser = await launchBrowser();
// The same Chrome under both sets of types; ours also needs what a canvas is driven with.
const plainBrowser = parityBrowser as unknown as OurBrowser;
const browser = await launch();
const images = await openImageTool(parityBrowser);
const report: string[] = ["| Picture | Pixels that differ |", "| --- | ---: |"];
const failures: string[] = [];

/** Where React has what a state clicks on. */
async function findTarget(url: string, shot: Shot): Promise<{ x: number; y: number } | undefined> {
  const target = TARGETS[shot.state.name];
  if (!target) return undefined;
  const context = await plainBrowser.newContext({
    viewport: { width: shot.width, height: heightOf(shot) },
    reducedMotion: "reduce",
  });
  try {
    const page = await context.newPage();
    await page.goto(url);
    await page.getByRole("img", { name: "Value over time" }).boundingBox();
    return await target.find(page);
  } finally {
    await context.close();
  }
}

async function shootOurs(url: string, shot: Shot, at?: { x: number; y: number }): Promise<Buffer> {
  const opened = await open(browser, {
    url,
    width: shot.width,
    height: heightOf(shot),
    theme: shot.theme,
    account: shot.state.account,
    hang: shot.state.api?.some(({ answer }) => answer === "hang") ?? false,
  });
  try {
    if (at) {
      await capture(opened);
      if (TARGETS[shot.state.name]?.act === "hover") await opened.page.mouse.move(at.x, at.y);
      else await opened.page.mouse.click(at.x, at.y);
    }
    const png = await capture(opened);
    const refused = opened.console.filter((line) => /content security policy|^error/i.test(line));
    if (refused.length > 0) throw new Error(refused.join("\n"));
    return png;
  } finally {
    if (opened.console.length > 0)
      console.log(`${shotName(shot)}: ${[...new Set(opened.console)].join("\n  ")}`);
    await opened.context.close();
  }
}

const dataUrl = (type: string, bytes: Buffer) =>
  `data:image/${type};base64,${bytes.toString("base64")}`;

async function sideBySide(page: Page, reference: Buffer, ours: Buffer): Promise<Buffer> {
  await page.setContent(
    `<body style="margin:0;display:flex;gap:8px;width:max-content;background:#f0f"><img src="${dataUrl("webp", reference)}"><img src="${dataUrl("png", ours)}"></body>`,
  );
  return page.screenshot({ fullPage: true });
}

const sheet = await (
  await plainBrowser.newContext({ viewport: { width: 800, height: 600 }, deviceScaleFactor: 1 })
).newPage();

async function shoot(shot: Shot, ourUrl: string, reactUrl: string | undefined): Promise<void> {
  const name = shotName(shot);
  try {
    const at = reactUrl ? await findTarget(reactUrl, shot) : undefined;
    const ours = await shootOurs(ourUrl, shot, at);
    await writeFile(join(outDir, `${name}.png`), ours);
    if (!reactUrl) return;
    await takeShot(parityBrowser, images, reactUrl, shot, referenceDir);
    const reference = await readFile(join(referenceDir, `${name}.webp`));
    const { differing, total } = await images.diff(reference, ours);
    report.push(`| ${name} | ${((100 * differing) / total).toFixed(2)}% |`);
    await writeFile(join(outDir, `${name}.side.png`), await sideBySide(sheet, reference, ours));
  } catch (error) {
    failures.push(name);
    console.error(`FAIL ${name}\n${error instanceof Error ? error.message : String(error)}`);
  }
}

await mkdir(outDir, { recursive: true });
for (const scenario of new Set(states.map(scenarioOf))) {
  const ours = await startServer({ scenario, webDir, command });
  const react = values.alone ? undefined : await startServer({ scenario, webDir: PATHS.webDir });
  try {
    for (const state of states.filter((candidate) => scenarioOf(candidate) === scenario))
      for (const shot of shotsOf(state)) await shoot(shot, ours.baseUrl, react?.baseUrl);
  } finally {
    await ours.stop();
    await react?.stop();
  }
}
await browser.close();
await parityBrowser.close();
if (!values.alone) await writeFile(join(outDir, "report.md"), `${report.join("\n")}\n`);
console.log(`${report.length - 2} compared, ${failures.length} failed: ${failures.join(", ")}`);
process.exitCode = failures.length > 0 ? 1 : 0;

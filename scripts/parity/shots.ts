/**
 * Screenshots and DOM dumps of every state, from any server that serves the app.
 *
 *   node scripts/parity/shots.ts --out <dir>                          every scenario, own servers
 *   node scripts/parity/shots.ts --out <dir> --server "<command>"     the same with another server
 *   node scripts/parity/shots.ts --out <dir> --base-url <url> [--scenario main]
 *                                      one scenario, against a server that already runs on it
 *
 * `--only <text,text>` keeps states whose name contains one of the texts, `--workers <n>` sets how
 * many pages are open at once, `--web-dir <dir>` serves another build than dist/.
 */
import { mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { PATHS } from "./parity.config.ts";
import { startServer } from "./server.ts";
import { launchBrowser } from "./shots/browser.ts";
import { openImageTool } from "./shots/image.ts";
import { shotName, takeShot } from "./shots/shoot.ts";
import {
  ALL_THEMES,
  BASE_THEME,
  DEFAULT_WORKERS,
  MANIFEST_FILE,
  WIDTHS,
} from "./shots/shots.config.ts";
import type { PageRoot, Shot, ShotState } from "./shots/shots.types.ts";
import { STATES } from "./shots/states/index.ts";

const DEFAULT_SCENARIO = "main";

const { values } = parseArgs({
  options: {
    out: { type: "string" },
    "base-url": { type: "string" },
    scenario: { type: "string" },
    server: { type: "string" },
    "web-dir": { type: "string", default: PATHS.webDir },
    only: { type: "string" },
    workers: { type: "string", default: String(DEFAULT_WORKERS) },
  },
});
if (!values.out) throw new Error("--out <dir> is required");
const outDir = resolve(values.out);
const baseUrl = values["base-url"]?.replace(/\/$/, "");
const only = values.only?.split(",");
const onlyScenario = values.scenario ?? (baseUrl ? DEFAULT_SCENARIO : undefined);

const scenarioOf = (state: ShotState) => state.scenario ?? DEFAULT_SCENARIO;
const shotsOf = (state: ShotState): Shot[] =>
  (state.widths ?? WIDTHS).flatMap((width) =>
    (state.themes ?? ALL_THEMES).map((theme) => ({ state, width, theme })),
  );

const wanted = STATES.filter(
  (state) =>
    (only?.some((text) => state.name.includes(text)) ?? true) &&
    (onlyScenario === undefined || scenarioOf(state) === onlyScenario),
);
// A running server can't be reset, so a state that changes its data would spoil the next one.
const states = baseUrl ? wanted.filter((state) => !state.fresh) : wanted;
if (states.length === 0) throw new Error("No state matches");
if (states.length < wanted.length)
  console.log(
    `Skipped with --base-url (they change the server): ${wanted
      .filter((state) => state.fresh)
      .map((state) => state.name)
      .join(", ")}`,
  );

const browser = await launchBrowser();
const images = await openImageTool(browser);
const manifest: Record<string, PageRoot> = {};
const failures: string[] = [];

async function shootAll(url: string, shots: readonly Shot[]): Promise<void> {
  const queue = [...shots];
  const work = async () => {
    for (let shot = queue.shift(); shot; shot = queue.shift()) {
      const name = shotName(shot);
      try {
        manifest[name] = (await takeShot(browser, images, url, shot, outDir)).root;
      } catch (error) {
        failures.push(name);
        console.error(`FAIL ${name}\n${error instanceof Error ? error.message : String(error)}`);
      }
    }
  };
  await Promise.all(Array.from({ length: Number(values.workers) }, work));
}

async function shootOn(scenario: string, shots: readonly Shot[]): Promise<void> {
  if (baseUrl) return shootAll(baseUrl, shots);
  const server = await startServer({
    scenario,
    webDir: resolve(values["web-dir"]),
    ...(values.server ? { command: values.server.split(" ") } : {}),
  });
  try {
    await shootAll(server.baseUrl, shots);
  } finally {
    await server.stop();
  }
}

/** Themes rarely change the DOM: a dump equal to the base theme's is dropped, and compare falls back. */
async function dropRepeatedDumps(): Promise<void> {
  const files = (await readdir(outDir)).filter((file) => file.endsWith(".json"));
  for (const file of files) {
    const base = file.replace(/\.[^.]+\.json$/, `.${BASE_THEME}.json`);
    if (file === base || file === MANIFEST_FILE || !files.includes(base)) continue;
    const [own, shared] = await Promise.all([
      readFile(join(outDir, file), "utf8"),
      readFile(join(outDir, base), "utf8"),
    ]);
    if (own === shared) await rm(join(outDir, file));
  }
}

await mkdir(outDir, { recursive: true });
const started = performance.now();
const shared = states.filter((state) => !state.fresh);
for (const scenario of new Set(shared.map(scenarioOf)))
  await shootOn(
    scenario,
    shared.filter((state) => scenarioOf(state) === scenario).flatMap(shotsOf),
  );
for (const state of states.filter((candidate) => candidate.fresh))
  for (const shot of shotsOf(state)) await shootOn(scenarioOf(state), [shot]);
await browser.close();
await dropRepeatedDumps();
const sorted = Object.fromEntries(Object.entries(manifest).sort(([a], [b]) => (a < b ? -1 : 1)));
await writeFile(join(outDir, MANIFEST_FILE), `${JSON.stringify(sorted, null, 1)}\n`);
const seconds = Math.round((performance.now() - started) / 1000);
console.log(
  `${Object.keys(manifest).length} shots of ${states.length} states in ${seconds} s, ${failures.length} failed`,
);
process.exitCode = failures.length > 0 ? 1 : 0;

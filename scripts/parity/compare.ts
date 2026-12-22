/**
 * Compares two folders written by shots.ts: every pixel and every element.
 *
 *   node scripts/parity/compare.ts <reference> <candidate> [--report <dir>] [--only <text,text>]
 *
 * Exits with 1 when a shot is missing, more than `--max-pixels` (a share, default 0.0002) of an
 * image differs, or any element does. The report is an HTML page, by default in .cache/parity.
 * `--dom-only` skips the images; the reference in git, fixtures/golden/dom, needs it.
 */
import { mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { basename, join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { diffLines, type LineDiff } from "./compare/diff.ts";
import { reportHtml, type ShotResult } from "./compare/report.ts";
import { PATHS } from "./parity.config.ts";
import { launchBrowser } from "./shots/browser.ts";
import { openImageTool, type ImageTool } from "./shots/image.ts";
import { BASE_THEME, MANIFEST_FILE } from "./shots/shots.config.ts";
import type { Manifest } from "./shots/shots.types.ts";

const DEFAULT_MAX_PIXELS = "0.0002";

const { values, positionals } = parseArgs({
  allowPositionals: true,
  options: {
    report: { type: "string", default: join(PATHS.work, "report") },
    "max-pixels": { type: "string", default: DEFAULT_MAX_PIXELS },
    "dom-only": { type: "boolean", default: false },
    only: { type: "string" },
  },
});
const [referenceArg, candidateArg] = positionals;
if (!referenceArg || !candidateArg) throw new Error("Usage: compare.ts <reference> <candidate>");
const reference = resolve(referenceArg);
const candidate = resolve(candidateArg);
const reportDir = resolve(values.report);
const maxPixels = Number(values["max-pixels"]);
const only = values.only?.split(",");

const readManifest = async (dir: string) =>
  JSON.parse(await readFile(join(dir, MANIFEST_FILE), "utf8")) as Manifest;

/** A dump that is missing equals the base theme's; see `dropRepeatedDumps` in shots.ts. */
async function readDom(dir: string, files: ReadonlySet<string>, name: string): Promise<string[]> {
  const own = `${name}.json`;
  const file = files.has(own) ? own : own.replace(/\.[^.]+\.json$/, `.${BASE_THEME}.json`);
  return (await readFile(join(dir, file), "utf8")).split("\n");
}

const [expected, actual] = await Promise.all([readManifest(reference), readManifest(candidate)]);
const filesIn = async (dir: string) => new Set(await readdir(dir));
const [expectedFiles, actualFiles] = await Promise.all([filesIn(reference), filesIn(candidate)]);

async function compareShot(name: string, images: ImageTool | undefined): Promise<ShotResult> {
  if (!actual[name]) return { name, missing: true, dom: [], pixels: 0, failed: true };
  const root: LineDiff[] = diffLines(
    [JSON.stringify(expected[name])],
    [JSON.stringify(actual[name])],
  );
  const dom = [
    ...root,
    ...diffLines(
      await readDom(reference, expectedFiles, name),
      await readDom(candidate, actualFiles, name),
    ),
  ];
  if (!images) return { name, dom, pixels: 0, failed: dom.length > 0 };
  const [before, after] = await Promise.all([
    readFile(join(reference, `${name}.webp`)),
    readFile(join(candidate, `${name}.webp`)),
  ]);
  // Equal files are equal pictures, and most of them are.
  const result = before.equals(after)
    ? { differing: 0, total: 1 }
    : await images.diff(before, after);
  const pixels = result.differing / result.total;
  const failed = dom.length > 0 || pixels > maxPixels;
  if (failed) {
    await writeFile(join(reportDir, `${name}.reference.webp`), before);
    await writeFile(join(reportDir, `${name}.candidate.webp`), after);
    if (result.overlay) await writeFile(join(reportDir, `${name}.diff.webp`), result.overlay);
  }
  return { name, dom, pixels, failed, images: failed, overlay: result.overlay !== undefined };
}

const names = Object.keys(expected).filter(
  (name) => only?.some((text) => name.includes(text)) ?? true,
);
if (names.length === 0) throw new Error("The reference holds no such shot");
await rm(reportDir, { recursive: true, force: true });
await mkdir(reportDir, { recursive: true });
const browser = values["dom-only"] ? undefined : await launchBrowser();
const images = browser && (await openImageTool(browser));
const results: ShotResult[] = [];
for (const name of names) results.push(await compareShot(name, images));
await browser?.close();

const failed = results.filter((result) => result.failed);
for (const { name, missing, dom, pixels } of failed)
  console.error(
    missing
      ? `FAIL ${name}: not in ${basename(candidate)}`
      : `FAIL ${name}: ${(pixels * 100).toFixed(3)}% of pixels, ${dom.length} DOM lines`,
  );
const reportFile = join(reportDir, "index.html");
await writeFile(reportFile, reportHtml(results, { reference, candidate }));
const uneven = results.filter((result) => !result.failed && result.pixels > 0);
if (uneven.length > 0)
  console.log(
    `${uneven.length} passed with a few other pixels, at most ${(Math.max(...uneven.map(({ pixels }) => pixels)) * 100).toFixed(4)}%`,
  );
const extra = Object.keys(actual).filter((name) => !expected[name]).length;
console.log(
  `${results.length} shots compared${images ? "" : " (DOM only)"}, ${failed.length} differ, ${extra} have no reference\n${reportFile}`,
);
process.exitCode = failed.length > 0 ? 1 : 0;

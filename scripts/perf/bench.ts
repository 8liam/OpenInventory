/**
 * Desktop benchmark. Usage:
 *   node scripts/perf/bench.ts --catalog-db <openinventory.db> [--root <repo>] [--out <json>] [--slim-catalog]
 * Needs `pnpm build` in <root> first. Opens real app windows while it runs.
 */
import { spawn, execFileSync, type ChildProcess } from "node:child_process";
import { once } from "node:events";
import { mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { parseArgs } from "node:util";
import { gzipSync } from "node:zlib";
import { DEFAULT_MARKETPLACE } from "../../src/lib/settings/settings.config.ts";
import { STORAGE_API } from "../../src/lib/storage/storage.config.ts";
import { COMPRESSION_OFF, ENV } from "../../server/server.config.ts";
import { buildBenchApp } from "./build.ts";
import { connect, sleep, type Page } from "./cdp.ts";
import { PAGE_HELPERS } from "./page-script.ts";
import { METRICS, OUT_DIR, PERF, type MetricId } from "./perf.config.ts";
import { seedDataDir } from "./seed.ts";
import { median, percentile, performanceScore } from "./stats.ts";

const { values: args } = parseArgs({
  options: {
    root: { type: "string", default: "." },
    "catalog-db": { type: "string" },
    out: { type: "string" },
    shots: { type: "string" },
    "slim-catalog": { type: "boolean", default: false },
  },
});
if (!args["catalog-db"]) throw new Error("--catalog-db is required");
const catalogDb = resolve(args["catalog-db"]);
const root = resolve(args.root);
const electron = createRequire(join(root, "package.json"))("electron") as unknown as string;
const BYTES_PER_KB = 1024;
const BYTES_PER_MB = 1024 * 1024;
const ROUTES = [
  "/items",
  "/storage",
  "/cases",
  "/terminals",
  "/tradeup",
  "/watchlist",
  "/settings",
  "/",
];

const appDir = await buildBenchApp(root);
const work = await mkdtemp(join(tmpdir(), "oi-perf-"));
const raw: Record<string, number[]> = {};
const record = (name: string, value: number) => {
  if (Number.isFinite(value)) (raw[name] ??= []).push(value);
};

async function stop(child: ChildProcess): Promise<void> {
  if (child.exitCode !== null) return;
  const exited = once(child, "exit");
  child.kill("SIGTERM");
  const force = setTimeout(() => child.kill("SIGKILL"), 5000);
  await exited;
  clearTimeout(force);
}

async function startupJs(): Promise<void> {
  const dist = join(root, "dist");
  const html = await readFile(join(dist, "index.html"), "utf8");
  const startup = [...html.matchAll(/(?:src|href)="(\/assets\/[^"]+\.js)"/g)].map(
    (m) => m[1] as string,
  );
  const size = async (file: string) =>
    gzipSync(await readFile(join(dist, file))).length / BYTES_PER_KB;
  let total = 0;
  for (const file of startup) total += await size(file);
  record("initialJs", total);
  let all = 0;
  for (const file of await readdir(join(dist, "assets")))
    if (file.endsWith(".js")) all += await size(join("assets", file));
  record("totalJs", all);
}

async function benchServer(run: number): Promise<void> {
  const dataDir = join(work, "server");
  await seedDataDir(dataDir, catalogDb, args["slim-catalog"]);
  const port = 4600 + run;
  const base = `http://127.0.0.1:${port}`;
  const start = performance.now();
  const child = spawn(electron, [join(appDir, "electron-dist", "server.mjs")], {
    stdio: "ignore",
    env: {
      ...process.env,
      ELECTRON_RUN_AS_NODE: "1",
      [ENV.port]: String(port),
      [ENV.dataDir]: dataDir,
      [ENV.webDir]: join(appDir, "dist"),
      // As the desktop shell sets it. Builds from before the setting ignore it.
      [ENV.compression]: COMPRESSION_OFF,
    },
  });
  try {
    for (;;) {
      if (child.exitCode !== null || performance.now() - start > PERF.timeoutMs)
        throw new Error("Server did not start");
      if (
        await fetch(`${base}/healthz`).then(
          (r) => r.ok,
          () => false,
        )
      )
        break;
      await sleep(2);
    }
    record("serverStart", performance.now() - start);
    if (run !== PERF.serverRuns - 1) return;

    const account = `account=${PERF.account.steamId}`;
    const prices = `currency=${PERF.currency}&marketplace=${DEFAULT_MARKETPLACE}`;
    const endpoints = {
      itemsApi: `${STORAGE_API.items}?${account}&${prices}`,
      dashboardApi: `${STORAGE_API.dashboard}?${account}&${prices}`,
      finderApi: `${STORAGE_API.tradeUpFinder}?${account}&${prices}&rarity=rarity_rare_weapon`,
      watchlistApi: `${STORAGE_API.watchlist}?${prices}`,
      searchApi: `${STORAGE_API.watchlistSearch}?q=${PERF.searchText}&${prices}`,
      casesApi: `${STORAGE_API.cases}?${account}`,
      staticIndex: "/",
    };
    for (const [name, path] of Object.entries(endpoints)) {
      for (let i = 0; i <= PERF.warmRequests; i++) {
        const sent = performance.now();
        const response = await fetch(base + path);
        const body = await response.arrayBuffer();
        if (!response.ok) throw new Error(`${path} returned ${response.status}`);
        // The first request is reported on its own: it pays for any cold caches.
        record(i === 0 ? `${name}First` : name, performance.now() - sent);
        if (i === 0) {
          record(`${name}WireKb`, Number(response.headers.get("content-length")) / BYTES_PER_KB);
          record(`${name}Kb`, body.byteLength / BYTES_PER_KB);
        }
      }
    }
    const rss = execFileSync("ps", ["-o", "rss=", "-p", String(child.pid)]).toString();
    record("serverRss", Number(rss) / BYTES_PER_KB);
  } finally {
    await stop(child);
  }
}

async function interact(page: Page, run: number): Promise<void> {
  const call = async <T>(expression: string) => {
    await page.evaluate(PAGE_HELPERS);
    return page.evaluate<T>(expression);
  };
  for (const pass of [0, 1])
    for (const route of ROUTES) {
      const ms = await call<number>(`bench.go(${JSON.stringify(route)})`);
      record("navigation", ms);
      record(`navigate ${route} ${pass === 0 ? "first" : "again"}`, ms);
      if (args.shots && run === 0 && pass === 1) {
        await sleep(600);
        const name = route === "/" ? "dashboard" : route.slice(1);
        await writeFile(join(args.shots, `${name}.png`), await page.screenshot());
      }
    }
  await call("bench.go('/items')");
  await sleep(500);
  for (const ms of await call<number[]>(`bench.type(${JSON.stringify(PERF.searchText)})`))
    record("search", ms);
  for (const ms of await call<number[]>("bench.scroll()")) record("scroll", ms);
  record("heap", (await page.heapBytes()) / BYTES_PER_MB);
  record("domNodes", await call<number>("document.getElementsByTagName('*').length"));
}

async function benchApp(run: number): Promise<void> {
  const userData = join(work, `app-${run}`);
  await seedDataDir(join(userData, "data"), catalogDb, args["slim-catalog"]);
  const debugPort = 9330 + run;
  const start = Date.now();
  const child = spawn(
    electron,
    [
      appDir,
      `--user-data-dir=${userData}`,
      `--remote-debugging-port=${debugPort}`,
      `--host-resolver-rules=${PERF.hostRules}`,
      "--disable-renderer-backgrounding",
      "--disable-backgrounding-occluded-windows",
      "--disable-background-timer-throttling",
    ],
    { stdio: ["ignore", "pipe", "pipe"] },
  );
  let output = "";
  child.stdout?.on("data", (chunk) => (output += String(chunk)));
  child.stderr?.on("data", (chunk) => (output += String(chunk)));
  try {
    const page = await connect(debugPort);
    let ready = 0;
    while (!ready) {
      // The first evaluations can land in the blank document that the navigation replaces.
      ready = await page
        .evaluate(PAGE_HELPERS)
        .then(() => page.evaluate<number>("bench.waitFor('/').then(() => Date.now())"))
        .catch(async (error) => {
          if (Date.now() - start > PERF.timeoutMs) throw error;
          await sleep(PERF.pollMs);
          return 0;
        });
    }
    record("launch", ready - start);
    record(
      "firstPaint",
      (await page.evaluate<number>(
        "performance.timeOrigin + (performance.getEntriesByName('first-contentful-paint')[0]?.startTime ?? NaN)",
      )) - start,
    );
    if (!output.includes(join(userData, "data")))
      throw new Error(`The app did not use the scratch data dir:\n${output}`);
    await interact(page, run);
    page.close();
  } finally {
    await stop(child);
  }
}

try {
  await startupJs();
  for (let run = 0; run < PERF.serverRuns; run++) await benchServer(run);
  for (let run = 0; run < PERF.electronRuns; run++) await benchApp(run);
} finally {
  await rm(work, { recursive: true, force: true });
}

const P95: readonly string[] = ["search", "scroll"];
const summary = Object.fromEntries(
  Object.entries(raw).map(([name, list]) => [
    name,
    {
      value: P95.includes(name) ? percentile(list, 95) : median(list),
      min: Math.min(...list),
      max: Math.max(...list),
      n: list.length,
    },
  ]),
);
const scored = Object.fromEntries(
  (Object.keys(METRICS) as MetricId[]).map((id) => [id, summary[id]?.value ?? Number.NaN]),
) as Record<MetricId, number>;
const result = { root, score: performanceScore(scored), summary };
const out = resolve(args.out ?? join(root, OUT_DIR, "result.json"));
await writeFile(out, `${JSON.stringify(result, null, 2)}\n`);
console.log(`performance ${result.score.toFixed(1)}/70 -> ${out}`);
for (const [name, s] of Object.entries(summary))
  console.log(
    `${name.padEnd(28)} ${s.value.toFixed(1).padStart(9)}  [${s.min.toFixed(1)}..${s.max.toFixed(1)}] n=${s.n}`,
  );

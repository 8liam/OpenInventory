/**
 * Loads the fixture and turns it into a data directory. Imports nothing from the app, so it keeps
 * working once the TypeScript is gone.
 *
 *   node scripts/parity/fixture.ts <scenario> <empty dir>
 */
import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { basename, extname, join, resolve } from "node:path";
import { DatabaseSync } from "node:sqlite";
import {
  CATALOG_KEY_PREFIX,
  CLOCK_MS,
  DB_FILE,
  PATHS,
  PRICE_KEY_PREFIX,
  SESSIONS_DIR,
} from "./parity.config.ts";
import type { GatewayFile, Scenario } from "./fixture.types.ts";

async function readJson<T>(path: string): Promise<T> {
  return JSON.parse(await readFile(path, "utf8")) as T;
}

export const loadGateway = () => readJson<GatewayFile>(PATHS.gateway);
export const loadScenarios = () => readJson<Readonly<Record<string, Scenario>>>(PATHS.scenarios);

export async function loadScenario(name: string): Promise<Scenario> {
  const scenario = (await loadScenarios())[name];
  if (!scenario) throw new Error(`Unknown scenario: ${name}`);
  return scenario;
}

async function jsonFiles(dir: string): Promise<[string, string][]> {
  const files = (await readdir(dir)).filter((file) => extname(file) === ".json").sort();
  return Promise.all(
    files.map(async (file) => [basename(file, ".json"), await readFile(join(dir, file), "utf8")]),
  );
}

/** Fills `dataDir` with the database and saved logins `scenario` starts from, then runs `extraSql`. */
export async function writeDataDir(dataDir: string, name: string, extraSql = ""): Promise<void> {
  const [scenario, gateway] = await Promise.all([loadScenario(name), loadGateway()]);
  await mkdir(join(dataDir, SESSIONS_DIR), { recursive: true });
  const db = new DatabaseSync(join(dataDir, DB_FILE));
  db.exec(await readFile(PATHS.schema, "utf8"));
  if (scenario.seedRows !== false) db.exec(await readFile(PATHS.seed, "utf8"));
  const putCache = db.prepare("INSERT INTO cache (key, value, fetched_at) VALUES (?, ?, ?)");
  for (const [file, text] of await jsonFiles(PATHS.catalog))
    putCache.run(`${CATALOG_KEY_PREFIX}${file}`, text, CLOCK_MS);
  for (const [file, text] of await jsonFiles(PATHS.priceBooks))
    putCache.run(`${PRICE_KEY_PREFIX}${file.replace("-", ":")}`, text, CLOCK_MS);
  // The seed knows every account; a row without a saved login would stop the server from starting.
  const kept = JSON.stringify(scenario.accounts.map(({ steamId }) => steamId));
  db.prepare("DELETE FROM accounts WHERE steam_id NOT IN (SELECT value FROM json_each(?))").run(
    kept,
  );
  db.exec(extraSql);
  db.close();
  for (const { steamId } of scenario.accounts) {
    const account = gateway[steamId];
    if (!account) throw new Error(`${name} uses an account that is not in the gateway file`);
    await writeFile(
      join(dataDir, SESSIONS_DIR, `${steamId}.json`),
      JSON.stringify(account.session),
      { mode: 0o600 },
    );
  }
}

if (import.meta.main) {
  const [name, dir] = process.argv.slice(2);
  if (!name || !dir) throw new Error("Usage: node scripts/parity/fixture.ts <scenario> <dir>");
  await writeDataDir(resolve(dir), name);
}

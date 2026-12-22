/** Paths, the frozen clock and the thresholds every parity tool shares. */
import { fileURLToPath } from "node:url";

const fromRoot = (path: string) => fileURLToPath(new URL(`../../${path}`, import.meta.url));

export const PATHS = {
  root: fromRoot(""),
  fixture: fromRoot("fixtures/parity"),
  catalog: fromRoot("fixtures/parity/catalog"),
  feeds: fromRoot("fixtures/parity/feeds"),
  priceBooks: fromRoot("fixtures/parity/price-books"),
  schema: fromRoot("fixtures/parity/schema.sql"),
  seed: fromRoot("fixtures/parity/seed.sql"),
  gateway: fromRoot("fixtures/parity/gateway.json"),
  scenarios: fromRoot("fixtures/parity/scenarios.json"),
  staticSite: fromRoot("fixtures/parity/static-site"),
  apiGoldens: fromRoot("fixtures/golden/api"),
  domGoldens: fromRoot("fixtures/golden/dom"),
  webDir: fromRoot("dist"),
  /** Git-ignored (`.cache`): candidate captures and the HTML report land here. */
  work: fromRoot(".cache/parity"),
} as const;

/** The one instant both servers and the browser believe it is: 2026-11-18T09:30:00Z. */
export const CLOCK_MS = Date.UTC(2026, 10, 18, 9, 30);
export const TIME_ZONE = "UTC";
export const LOCALE = "en-US";

export const ACCOUNTS = {
  main: "76561198000000001",
  trade: "76561198000000002",
  /** Not in the seed: the account the approved QR sign-in adds. */
  added: "76561198000000003",
  /** Never tracked by any scenario. */
  unknown: "76561198000000099",
} as const;

/** How the harness tells a server under test which fixture to serve. See docs/rust/architecture.md. */
export const PARITY_ENV = {
  clockMs: "PARITY_CLOCK_MS",
  fixtureDir: "PARITY_FIXTURE_DIR",
  scenario: "PARITY_SCENARIO",
} as const;

export const SERVER_ENV = {
  host: "OPENINVENTORY_HOST",
  port: "OPENINVENTORY_PORT",
  dataDir: "OPENINVENTORY_DATA_DIR",
  webDir: "OPENINVENTORY_WEB_DIR",
} as const;

export const SERVER = {
  host: "127.0.0.1",
  startTimeoutMs: 20_000,
  pollMs: 25,
  stopTimeoutMs: 6_000,
} as const;

export const CATALOG_KEY_PREFIX = "items:";
export const PRICE_KEY_PREFIX = "prices:v2:";
export const DB_FILE = "openinventory.db";
export const SESSIONS_DIR = "sessions";

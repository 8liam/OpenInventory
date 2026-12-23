// The made-up data of somebody who used the released Electron app, and whether another app has it.

import { spawnSync } from "node:child_process";
import { appendFileSync, existsSync, mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { lookup } from "node:dns/promises";
import { join } from "node:path";

import { check, USER_DATA } from "./app.mjs";
import { evaluate, originOf } from "./browser.mjs";

const IS_WINDOWS = process.platform === "win32";
export const APP_SETTINGS = join(USER_DATA, "data", "app-settings.json");
const DATABASE = join(USER_DATA, "data", "openinventory.db");
const SESSIONS = join(USER_DATA, "data", "sessions");
const WATCHED = "AK-47 | Redline (Field-Tested)";
const PRICES = { currency: "AUD", marketplace: "buff163" };
const ACCOUNT = { steamId: "76561198000000001", displayName: "Made Up", label: "trade" };
/** What a Steam client's own login is for. The apps take no other. */
const AUDIENCES = ["client", "web", "renew", "derive"];
/** What both apps ask for a way to Steam. */
const STEAM = "api.steampowered.com";
const LOOPBACK = ["127.0.0.1", "::1"];

/** Every key the React app stores. Chromium writes the last value as UTF-16, the rest as Latin-1. */
const SETTINGS = {
  "openinventory:settings": JSON.stringify({ ...PRICES, theme: "dark" }),
  "openinventory.itemView": "list",
  "openinventory:selected-account": ACCOUNT.steamId,
  "openinventory:organiser-rules": '[{"name":"old"}]',
  [`openinventory:organiser-rules:${ACCOUNT.steamId}`]: '[{"name":"\u2622 \u00e9"}]',
};
const STORED = `JSON.stringify(Object.fromEntries(Object.keys(${JSON.stringify(SETTINGS)}).map((key) => [key, localStorage.getItem(key)])))`;

/** Both apps sign in with every login they find. This machine must not reach Steam with it. */
async function closeSteam() {
  const isClosed = async () => {
    const found = await lookup(STEAM, { all: true });
    return found.every(({ address }) => LOOPBACK.includes(address));
  };
  if (!(await isClosed())) {
    const lines = LOOPBACK.map((address) => `\n${address} ${STEAM}`).join("");
    if (IS_WINDOWS) {
      appendFileSync(join(process.env.SystemRoot, "System32", "drivers", "etc", "hosts"), lines);
    } else {
      spawnSync("sudo", ["tee", "-a", "/etc/hosts"], { input: `${lines}\n` });
    }
  }
  check(await isClosed(), "Steam cannot be reached from here");
}

/** A login both apps take for one and Steam does not. For before that app starts. */
export async function saveLogin() {
  if (!process.env.CI) throw new Error("This uses your own OpenInventory folder. Run it on CI.");
  await closeSteam();
  const part = (value) => Buffer.from(JSON.stringify(value)).toString("base64url");
  const claims = { iss: "steam", sub: ACCOUNT.steamId, aud: AUDIENCES, exp: 4102444800 };
  const refreshToken = `${part({ alg: "none" })}.${part(claims)}.made-up`;
  const { steamId, displayName } = ACCOUNT;
  const login = { refreshToken, accountName: "made_up", steamId, displayName };
  mkdirSync(SESSIONS, { recursive: true });
  writeFileSync(join(SESSIONS, `${steamId}.json`), JSON.stringify(login));
}

async function send(origin, path, body) {
  const response = await fetch(origin + path, {
    method: "POST",
    headers: { "content-type": "application/json" },
    body: JSON.stringify(body),
  });
  check(response.ok, `the old app takes ${path} (${response.status})`);
}

/** Uses the Electron app as its user would: settings, a watched item and a label. */
export async function fill(debugPort) {
  const origin = await originOf(debugPort);
  await evaluate(
    debugPort,
    `for (const [key, value] of Object.entries(${JSON.stringify(SETTINGS)})) localStorage.setItem(key, value)`,
  );
  await send(origin, "/api/watchlist/add", { marketHashName: WATCHED, ...PRICES });
  await send(origin, "/api/accounts/label", { accountId: ACCOUNT.steamId, label: ACCOUNT.label });
  await checkData(origin);
}

export async function checkOldSettings(debugPort) {
  const stored = await evaluate(debugPort, STORED);
  check(stored === JSON.stringify(SETTINGS), "the old app has the settings");
}

/** The new app's server is there for its own window only. What it has made of the data shows in the
 * database, and in what the old app finds when somebody goes back to it. */
export async function checkClosedServer(origin) {
  for (const path of ["/api/state", `/api/watchlist?${new URLSearchParams(PRICES)}`]) {
    const { status } = await fetch(origin + path, { signal: AbortSignal.timeout(5000) });
    check(status === 401, `${path} answers its own window only: ${status}`);
  }
  const { DatabaseSync } = await import("node:sqlite");
  const database = new DatabaseSync(DATABASE, { readOnly: true });
  const watched = database.prepare("SELECT market_hash_name AS name FROM watchlist").all();
  const accounts = database.prepare("SELECT steam_id AS steamId, label FROM accounts").all();
  database.close();
  const names = watched.map(({ name }) => name).join();
  check(names === WATCHED, `the watchlist is "${names}"`);
  const known = accounts.map(({ steamId, label }) => `${steamId} ${label}`).join();
  check(known === `${ACCOUNT.steamId} ${ACCOUNT.label}`, `the accounts are "${known}"`);
  check(existsSync(join(SESSIONS, `${ACCOUNT.steamId}.json`)), "the login is still there");
}

/** What is in the database and in the saved logins, from the old app while it runs. */
export async function checkData(origin) {
  const watched = await fetch(`${origin}/api/watchlist?${new URLSearchParams(PRICES)}`);
  const { entries } = await watched.json();
  const names = entries.map(({ marketHashName }) => marketHashName).join();
  check(names === WATCHED, `the watchlist is "${names}"`);
  const { accounts } = await (await fetch(`${origin}/api/state`)).json();
  const known = accounts.map(({ steamId, displayName, label }) => ({ steamId, displayName, label }));
  check(
    JSON.stringify(known) === JSON.stringify([ACCOUNT]),
    `the accounts are ${JSON.stringify(known)}`,
  );
  // Without Steam there is no more to it than that the app tries.
  const { status } = accounts[0].snapshot.auth;
  check(status === "connecting", `it signs in with the saved login: ${status}`);
}

export function checkSettingsCameOver() {
  const { "openinventory:electron-import": marker, ...values } = JSON.parse(
    readFileSync(APP_SETTINGS, "utf8"),
  );
  check(marker === "done", "the settings are marked as brought over");
  for (const [key, value] of Object.entries(SETTINGS)) {
    check(values[key] === value, `${key} came over`);
  }
}

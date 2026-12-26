// Moves from the released Electron app to this one, on a machine that has both:
//
//   node crates/ui/tests/app/handover.mjs <old app> <new app>
//
// It uses the real settings folder of whoever runs it, so it only runs on CI.

import { createHash } from "node:crypto";
import { existsSync, lstatSync, mkdirSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

import { check, exitOf, killAll, picture, quit, says, start, until, USER_DATA, windowPlace, windowTitle } from "./app.mjs";
import { close, originOf } from "./browser.mjs";
import { APP_SETTINGS, checkClosedServer, checkData, checkOldSettings, checkSettingsCameOver, fill, saveLogin } from "./data.mjs";

const DEBUG_PORT = 9333;
/** Where the old app looks for updates. */
const UPDATE_HOST = "github.com";
const DATABASE = join(USER_DATA, "Local Storage", "leveldb");
const LOCKS = ["SingletonLock", "SingletonSocket", "SingletonCookie", "lockfile"];

const [oldApp, newApp] = process.argv.slice(2);

function startOld() {
  // It would find the newest release of this app, and on Windows install it over itself as it quits.
  const args = [`--remote-debugging-port=${DEBUG_PORT}`, `--host-resolver-rules=MAP ${UPDATE_HOST} ~NOTFOUND`];
  // Unpacked from its AppImage it cannot use Chromium's sandbox.
  if (process.platform === "linux") args.push("--no-sandbox");
  return start(oldApp, { args });
}

function originIn({ log }) {
  return /listening on (http:\/\/127\.0\.0\.1:\d+)/.exec(log)[1];
}

/** What Chromium's files hold, whoever has touched them. */
function fingerprint() {
  const files = readdirSync(DATABASE).filter((name) => name !== "LOCK");
  const hashes = files.sort().map((name) => {
    const hash = createHash("sha256").update(readFileSync(join(DATABASE, name)));
    return `${name} ${hash.digest("hex")}`;
  });
  return hashes.join("\n");
}

function locksLeft() {
  return LOCKS.filter((name) => lstatSync(join(USER_DATA, name), { throwIfNoEntry: false }));
}

async function handOver() {
  await saveLogin();
  const old = startOld();
  await fill(DEBUG_PORT);

  const app = start(newApp);
  await says(app, "waiting for the old app to quit");
  await picture("1-old-app-still-open");
  check(!existsSync(APP_SETTINGS), "nothing is brought over while the old app runs");
  check((await exitOf(old, 1)) === "still running", "the old app is left alone");
  await checkOldSettings(DEBUG_PORT);
  await close(DEBUG_PORT);
  check((await exitOf(old, 60)) === 0, "the old app quits");
  const before = fingerprint();

  await says(app, "the app is open");
  checkSettingsCameOver();
  await checkClosedServer(originIn(app));
  if (process.platform !== "darwin") {
    const title = windowTitle(app);
    check(title === "OpenInventory", `its window is called OpenInventory: ${title}`);
  }
  // The other two systems have no title bar here: one is without a window manager, the other's app
  // draws under it.
  if (process.platform === "win32") {
    const { window, free } = windowPlace(app);
    const isInside = [0, 1].every((edge) => window[edge] >= free[edge] && window[edge + 2] <= free[edge + 2]);
    check(isInside, `its window ${window} is on the free part of the screen ${free}`);
  }
  await picture("2-new-app");
  return { app, before };
}

async function startEverythingAgain(app) {
  const oldAgain = startOld();
  check((await exitOf(oldAgain, 60)) === 0, "the old app ends when the new one runs");
  // On Windows the old app tells nobody.
  const told = process.platform === "win32" ? 0 : 1;
  await says(app, "started a second time", told);
  const second = start(newApp);
  check((await exitOf(second, 30)) === 0, "a second start of the new app ends");
  await says(app, "started a second time", told + 1);
  check((await exitOf(app, 1)) === "still running", "the first one stays");
  await checkClosedServer(originIn(app));
}

async function quitInOrder(app, before) {
  quit(app);
  check((await exitOf(app, 30)) === 0, "the new app quits in order");
  check(app.log.includes("[desktop] stopped"), "it stopped its server first");
  check(locksLeft().length === 0, `no lock is left: ${locksLeft()}`);
  check(fingerprint() === before, "Chromium's files are as the old app left them");
}

/** Somebody who does not like the new app can go on with the old one. */
async function goBack() {
  const old = startOld();
  await checkData(await originOf(DEBUG_PORT));
  await close(DEBUG_PORT);
  check((await exitOf(old, 60)) === 0, "and quits");
}

async function failToStart() {
  const file = join(USER_DATA, "a-file");
  writeFileSync(file, "");
  const app = start(newApp, { env: { OPENINVENTORY_DATA_DIR: file } });
  await says(app, "OpenInventory could not start its local server.");
  await picture("3-could-not-start");
  check((await exitOf(app, 1)) === "still running", "it waits until the message is read");
  quit(app);
  // Windows closes one of its two windows, and either ends it.
  await until("the end", 30, async () => (await exitOf(app, 1)) === 0);
}

if (!process.env.CI) throw new Error("This uses your own OpenInventory folder. Run it on CI.");
check(!existsSync(USER_DATA), "nobody has used the app here");
mkdirSync(process.env.PICTURES ?? "window", { recursive: true });
try {
  const { app, before } = await handOver();
  await startEverythingAgain(app);
  await quitInOrder(app, before);
  await sleep(1000);
  await goBack();
  await failToStart();
} catch (error) {
  await picture("0-failed");
  throw error;
} finally {
  killAll();
}

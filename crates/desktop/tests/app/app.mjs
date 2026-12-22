// Drives a built app from outside, for the checks in this folder.

import { spawn, spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { homedir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

export const ORIGIN = "http://127.0.0.1";
export const IS_WINDOWS = process.platform === "win32";

/** The system folder with every app's settings, which Electron calls `appData`. */
function settingsFolder() {
  if (IS_WINDOWS) return process.env.APPDATA;
  if (process.platform === "darwin") return join(homedir(), "Library", "Application Support");
  return process.env.XDG_CONFIG_HOME ?? join(homedir(), ".config");
}

export const USER_DATA = join(settingsFolder(), "openinventory");

export function check(holds, what) {
  if (!holds) throw new Error(`Failed: ${what}`);
  console.log(`ok: ${what}`);
}

export async function until(what, seconds, probe) {
  const deadline = Date.now() + seconds * 1000;
  let last;
  while (Date.now() < deadline) {
    try {
      const found = await probe();
      if (found) return found;
    } catch (error) {
      last = error;
    }
    await sleep(250);
  }
  throw new Error(`Timed out after ${seconds}s: ${what}`, { cause: last });
}

export function start(command, args = [], env = {}) {
  console.log(`starting ${command} ${args.join(" ")}`);
  const child = spawn(command, args, { stdio: "inherit", env: { ...process.env, ...env } });
  const exited = new Promise((resolve, reject) => {
    child.once("error", reject);
    child.once("exit", (code, signal) => resolve(signal ?? code));
  });
  return { child, exited };
}

export async function exitOf({ exited }, seconds) {
  const timedOut = sleep(seconds * 1000, "still running", { ref: false });
  return Promise.race([exited, timedOut]);
}

/** Asks the app to quit the way its system does: a signal, or closing its window. */
export function quit({ child }) {
  if (IS_WINDOWS) spawnSync("taskkill", ["/PID", String(child.pid)], { stdio: "inherit" });
  else child.kill("SIGTERM");
}

export function savedPort() {
  const file = join(USER_DATA, "server-port.json");
  return existsSync(file) ? JSON.parse(readFileSync(file, "utf8")).port : undefined;
}

export async function isServing(port) {
  const response = await fetch(`${ORIGIN}:${port}/healthz`);
  return (await response.text()) === "ok";
}

/** Waits until the app serves its page on the port it saved, and returns that port. */
export async function serving() {
  const port = await until("the port file", 30, savedPort);
  await until("the server answers", 60, () => isServing(port));
  const page = await fetch(`${ORIGIN}:${port}/`);
  check(page.ok && (await page.text()).includes('<div id="root">'), "it serves the web app");
  return port;
}

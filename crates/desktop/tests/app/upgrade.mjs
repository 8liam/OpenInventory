// Moves from the released Electron app to this one, as a user's machine would:
//
//   node tests/app/upgrade.mjs <old app> <new app> [<folder with the update> <old app's resources>]
//
// The old app gets settings, then finds the update in the folder and installs it as it quits. On
// macOS it does not install updates, so there the new app is only started after it. Then the new
// app has to have the settings.

import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { homedir } from "node:os";
import { basename, join } from "node:path";

import { check, exitOf, IS_WINDOWS, quit, savedPort, serving, start, until, USER_DATA } from "./app.mjs";
import { close, evaluate } from "./browser.mjs";

const OLD_DEBUG_PORT = 9333;
const NEW_DEBUG_PORT = 9334;
/** One value Chromium stores as Latin-1, one it stores as UTF-16. */
const SETTINGS = {
  "openinventory:settings": '{"currency":"AUD","upgrade":"latin-1"}',
  "openinventory:upgrade": "utf-16 \u2622",
};
const STORED = `JSON.stringify(Object.fromEntries(Object.keys(${JSON.stringify(SETTINGS)}).map((key) => [key, localStorage.getItem(key)])))`;

const [oldApp, newApp, updates, oldResources] = process.argv.slice(2);

function serveUpdates() {
  const server = createServer((request, response) => {
    const file = join(updates, basename(new URL(request.url, "http://localhost").pathname));
    console.log(`update server: ${request.method} ${request.url}`);
    if (!existsSync(file)) return response.writeHead(404).end();
    response.end(readFileSync(file));
  });
  return new Promise((resolve) => server.listen(0, "127.0.0.1", () => resolve(server)));
}

function updaterCache() {
  const root = IS_WINDOWS
    ? process.env.LOCALAPPDATA
    : (process.env.XDG_CACHE_HOME ?? join(homedir(), ".cache"));
  return join(root, "openinventory-updater", "pending");
}

/** WebKit keeps localStorage in SQLite files, with the text as UTF-16 in one piece. */
function isInFiles(folder, text) {
  const wanted = Buffer.from(text, "utf16le");
  return readdirSync(folder, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .some((entry) => readFileSync(join(entry.parentPath, entry.name)).includes(wanted));
}

function isRunning(name) {
  const { stdout } = spawnSync("tasklist", ["/FO", "CSV", "/NH", "/FI", `IMAGENAME eq ${name}`]);
  return stdout.toString().includes(`"${name}"`);
}

const feed = updates && (await serveUpdates());
if (feed) {
  const url = `http://127.0.0.1:${feed.address().port}`;
  const config = `provider: generic\nurl: ${url}\nupdaterCacheDirName: openinventory-updater\n`;
  writeFileSync(join(oldResources, "app-update.yml"), config);
}

const old = start(oldApp, [
  `--remote-debugging-port=${OLD_DEBUG_PORT}`,
  // Its AppImage cannot use Chromium's sandbox on the CI machine.
  ...(process.platform === "linux" ? ["--no-sandbox"] : []),
]);
const oldPort = await serving();
await evaluate(
  OLD_DEBUG_PORT,
  `for (const [key, value] of Object.entries(${JSON.stringify(SETTINGS)})) localStorage.setItem(key, value)`,
);
check((await evaluate(OLD_DEBUG_PORT, STORED)) === JSON.stringify(SETTINGS), "the old app has settings");
if (feed) {
  await until("the old app downloads the update", 120, () =>
    existsSync(join(updaterCache(), "update-info.json")),
  );
}
await close(OLD_DEBUG_PORT);
check((await exitOf(old, 60)) === 0, "the old app quits");
feed?.close();
if (feed) await until("the new app is there", 180, () => existsSync(newApp));
if (feed && IS_WINDOWS) {
  const installer = readdirSync(updates).find((name) => name.endsWith(".exe"));
  await until("the installer is done", 180, () => !isRunning(installer));
  check(!isRunning("OpenInventory.exe"), "closing the app opens nothing");
}

const updated = start(newApp, [], {
  WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${NEW_DEBUG_PORT}`,
});
check((await serving()) === oldPort && savedPort() === oldPort, "the new app keeps the port");
await until("the settings are handed over", 60, () =>
  existsSync(join(USER_DATA, "electron-storage-imported")),
);
if (IS_WINDOWS) {
  const stored = await evaluate(NEW_DEBUG_PORT, STORED);
  check(stored === JSON.stringify(SETTINGS), "the new page has the settings");
} else {
  const folder =
    process.platform === "darwin"
      ? join(homedir(), "Library", "WebKit")
      : join(process.env.XDG_DATA_HOME ?? join(homedir(), ".local", "share"), "com.openinventory.app");
  for (const text of Object.values(SETTINGS)) {
    await until(`the webview stored ${text}`, 60, () => isInFiles(folder, text));
  }
  check(true, "the new page has the settings");
}
quit(updated);
check((await exitOf(updated, 20)) === 0, "the new app quits in order");

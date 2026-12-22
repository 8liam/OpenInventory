// Reads the manifests with electron-updater's own code, which is what the installed Electron apps do.
//
//   ELECTRON_UPDATER=<folder of the package> node --test tests/update-manifests.test.mjs

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";

import { writeManifests } from "../update-manifests.mjs";

const require = createRequire(import.meta.url);
const updater = process.env.ELECTRON_UPDATER ?? "electron-updater";
const { findFile, parseUpdateInfo, resolveFiles } = require(
  join(updater, "out/providers/Provider.js"),
);

const VERSION = "1.12.0";
const BASE = new URL(`https://github.com/8liam/OpenInventory/releases/download/v${VERSION}/`);
const PACKAGES = [
  "win-x64.exe",
  "linux-x86_64.AppImage",
  "mac-x64.zip",
  "mac-arm64.zip",
  "mac-x64.dmg",
  "mac-arm64.dmg",
].map((ending) => `OpenInventory-${VERSION}-${ending}`);

const folder = mkdtempSync(join(tmpdir(), "manifests-"));
for (const name of PACKAGES) writeFileSync(join(folder, name), `made up ${name}`);
writeManifests(folder, VERSION);

const read = (path) => parseUpdateInfo(readFileSync(path, "utf8"), path, path);
const released = (name) =>
  read(new URL(`../../tests/updates/v0.11.0/${name}`, import.meta.url).pathname);

function checkFile({ url, info }, name) {
  const content = `made up ${name}`;
  assert.equal(url.href, `${BASE.href}${name}`);
  assert.equal(info.size, content.length);
  assert.equal(info.sha512, createHash("sha512").update(content).digest("base64"));
}

for (const [name, extension, expected] of [
  ["latest.yml", "exe", PACKAGES[0]],
  ["latest-linux.yml", "AppImage", PACKAGES[1]],
]) {
  test(`electron-updater finds the package in ${name}`, () => {
    const info = read(join(folder, name));
    assert.equal(info.version, VERSION);
    const files = resolveFiles(info, BASE);
    assert.equal(files.length, 1);
    checkFile(findFile(files, extension), expected);
  });
}

test("the Mac manifest has all four packages", () => {
  const files = resolveFiles(read(join(folder, "latest-mac.yml")), BASE);
  assert.deepEqual(
    files.map(({ info }) => info.url),
    PACKAGES.slice(2),
  );
  files.forEach((file, index) => checkFile(file, PACKAGES[index + 2]));
});

test("the fields are those of the last release electron-builder made", () => {
  for (const name of ["latest.yml", "latest-linux.yml", "latest-mac.yml"]) {
    const ours = read(join(folder, name));
    const theirs = released(name);
    assert.deepEqual(Object.keys(ours), Object.keys(theirs));
    assert.equal(ours.path, ours.files[0].url);
    assert.equal(ours.sha512, ours.files[0].sha512);
    assert.equal(typeof ours.releaseDate, typeof theirs.releaseDate);
    const generic = (info) => info.files.map(({ url }) => url.replaceAll(info.version, "V"));
    assert.deepEqual(generic(ours), generic(theirs));
  }
});

test("a missing package and a version of another kind are errors", () => {
  assert.throws(() => writeManifests(folder, "1.12.1"), /ENOENT/);
  assert.throws(() => writeManifests(folder, "v1.12.0"), /not a version/);
});

// Writes latest.yml, latest-linux.yml and latest-mac.yml next to a release's packages:
//
//   node update-manifests.mjs <folder> 1.2.3
//
// They have the format of electron-builder, because electron-updater in the installed Electron apps
// reads them too. crates/ui/src/updates/manifest.rs is the other reader. A package that is missing
// is an error: a release without it would leave that system without updates.

import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

const VERSION = /^\d+\.\d+\.\d+$/;

/** In electron-builder's order: updates on macOS come from the zip, and the first file is `path`. */
const PACKAGES = {
  "latest.yml": ["win-x64.exe"],
  "latest-linux.yml": ["linux-x86_64.AppImage"],
  "latest-mac.yml": ["mac-x64.zip", "mac-arm64.zip", "mac-x64.dmg", "mac-arm64.dmg"],
};

function describe(folder, url) {
  const content = readFileSync(join(folder, url));
  const sha512 = createHash("sha512").update(content).digest("base64");
  return { url, sha512, size: content.length };
}

export function manifest(folder, version, endings, releaseDate) {
  const files = endings.map((ending) => describe(folder, `OpenInventory-${version}-${ending}`));
  const lines = [
    `version: ${version}`,
    "files:",
    ...files.flatMap(({ url, sha512, size }) => [
      `  - url: ${url}`,
      `    sha512: ${sha512}`,
      `    size: ${size}`,
    ]),
    `path: ${files[0].url}`,
    `sha512: ${files[0].sha512}`,
    `releaseDate: '${releaseDate}'`,
  ];
  return `${lines.join("\n")}\n`;
}

export function writeManifests(folder, version, names = Object.keys(PACKAGES)) {
  if (!VERSION.test(version)) throw new Error(`${version} is not a version like 1.2.3`);
  const releaseDate = new Date().toISOString();
  for (const name of names) {
    writeFileSync(join(folder, name), manifest(folder, version, PACKAGES[name], releaseDate));
  }
}

if (import.meta.url === pathToFileURL(process.argv[1]).href) {
  // The names of single manifests may follow, for a build that has only some of the packages.
  const [folder, version, ...names] = process.argv.slice(2);
  if (!folder || !version) throw new Error("Usage: update-manifests.mjs <folder> <version> [name]");
  writeManifests(folder, version, names.length > 0 ? names : undefined);
}

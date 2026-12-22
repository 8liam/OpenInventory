// Writes the files installed apps look for updates in, next to the release's downloads:
//
//   node packaging/update-manifests.mjs <folder> 1.2.3
//
// latest.yml, latest-linux.yml and latest-mac.yml are for the Electron versions (electron-updater
// reads them). latest.json is for this app, and is only written when the downloads are signed.

import { createHash } from "node:crypto";
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const RELEASES = "https://github.com/8liam/OpenInventory/releases";

const [folder, version] = process.argv.slice(2);
if (!folder || !version) throw new Error("Usage: update-manifests.mjs <folder> <version>");

const download = (suffix) => `OpenInventory-${version}-${suffix}`;
const WINDOWS = download("win-x64.exe");
const LINUX = download("linux-x86_64.AppImage");
const MACS = { aarch64: download("mac-arm64.dmg"), x86_64: download("mac-x64.dmg") };

const isHere = (name) => existsSync(join(folder, name));
const releaseDate = new Date().toISOString();

function electronManifest(name, downloads) {
  const files = downloads.filter(isHere).map((url) => {
    const content = readFileSync(join(folder, url));
    const sha512 = createHash("sha512").update(content).digest("base64");
    return { url, sha512, size: content.length };
  });
  if (files.length === 0) return;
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
  writeFileSync(join(folder, name), `${lines.join("\n")}\n`);
}

electronManifest("latest.yml", [WINDOWS]);
electronManifest("latest-linux.yml", [LINUX]);
electronManifest("latest-mac.yml", Object.values(MACS));

const signed = Object.entries({ "windows-x86_64": WINDOWS, "linux-x86_64": LINUX })
  .filter(([, name]) => isHere(`${name}.sig`))
  .map(([platform, name]) => [
    platform,
    {
      url: `${RELEASES}/download/v${version}/${name}`,
      signature: readFileSync(join(folder, `${name}.sig`), "utf8").trim(),
    },
  ]);
if (signed.length > 0) {
  // macOS only reads the version, and opens the release's page itself.
  const macs = Object.entries(MACS).map(([arch, name]) => [
    `darwin-${arch}`,
    { url: `${RELEASES}/download/v${version}/${name}`, signature: "" },
  ]);
  const platforms = Object.fromEntries([...signed, ...macs]);
  const manifest = { version, pub_date: releaseDate, platforms };
  writeFileSync(join(folder, "latest.json"), `${JSON.stringify(manifest, null, 2)}\n`);
}

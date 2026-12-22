// Prints what a bundle adds to tauri.conf.json, for `tauri build --config`:
//
//   node packaging/bundle-config.mjs 1.2.3 > bundle.json
//
// The version comes from the git tag. The web app is here and not in tauri.conf.json because every
// `cargo check` would need it built. Updates are on when there is a key pair; without one the
// bundle is the same but never looks for updates.

const [version] = process.argv.slice(2);
if (!/^\d+\.\d+\.\d+$/.test(version ?? "")) {
  throw new Error("Usage: bundle-config.mjs <major.minor.patch>");
}

const publicKey = process.env.UPDATER_PUBLIC_KEY ?? "";
const hasPrivateKey = Boolean(process.env.TAURI_SIGNING_PRIVATE_KEY);
if (Boolean(publicKey) !== hasPrivateKey) {
  throw new Error("Set both UPDATER_PUBLIC_KEY and TAURI_SIGNING_PRIVATE_KEY, or neither");
}

const config = {
  version,
  bundle: {
    resources: { "../web/dist/": "web/" },
    createUpdaterArtifacts: hasPrivateKey,
  },
  plugins: { updater: { pubkey: publicKey } },
};
console.log(JSON.stringify(config, null, 2));

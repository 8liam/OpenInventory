# The desktop app in Rust

`crates/desktop` (`oi-desktop`) replaces `electron/`. It is a Tauri 2 app that runs `oi-server` in
its own process and shows it in the system's webview.

It is a workspace member but not a default one, because it needs the system's webview libraries.
`desktop.yml` checks it on macOS, Windows and Linux; `rust.yml` leaves it out.

## Build

Build the web app first (`trunk build --release` in `crates/web`). Then, in `crates/desktop`:

```sh
node packaging/bundle-config.mjs 1.2.3 > /tmp/bundle.json
npx @tauri-apps/cli@2.13.1 build --config /tmp/bundle.json
```

`bundle-config.mjs` adds the version, the web app and the update key. A build without it has no web
app in it.

## How it works

| File                       | Does                                                                      |
| -------------------------- | ------------------------------------------------------------------------- |
| `src/main.rs`              | Startup, shutdown, what the app holds on to                               |
| `src/server/port.rs`       | The saved port. The page's localStorage belongs to it                     |
| `src/server/supervisor.rs` | Restarts a server that dies: three times, half a second apart             |
| `src/window.rs`            | The window, blocked navigation, the commands the page may call            |
| `src/updates.rs`           | Update checks                                                             |
| `src/electron/`            | What the Electron version leaves behind                                   |
| `installer/hooks.nsh`      | Removes the Electron version on Windows                                   |
| `tests/app/`               | Scripts that drive a built app on CI, and update the released one to it   |

The port is bound once and held until the app quits. No other program can take it while the server
starts or restarts, which was possible before.

The page can call no command except zooming the webview (macOS and Linux) and moving or maximising
the window (macOS, which has no title bar). Only the app's exact origin may call them. The plugins'
own commands are not allowed. The server listens on `127.0.0.1`, as before.

## Data

| What                              | Where                                                 | After the switch                    |
| --------------------------------- | ----------------------------------------------------- | ----------------------------------- |
| Database, Steam sessions, port    | `openinventory` in the system's settings folder       | Used where they are                 |
| Settings, theme, selected account | Chromium's LevelDB in that folder, then the webview's | Copied once, on the first start     |

The copy only covers the saved port. Versions before 0.10.1 took a new port on every start, so they
had no lasting settings to copy. When the saved port is busy, the copy waits for the next start. The
LevelDB is copied before it is read, and never changed.

Chromium's caches stay in the folder and are no longer used.

## Moving installed Electron apps over

An installed app reads `latest.yml` (Windows), `latest-linux.yml` or `latest-mac.yml` from the
newest GitHub release. A release therefore needs these names:

| File                                             | For                                         |
| ------------------------------------------------ | ------------------------------------------- |
| `OpenInventory-<version>-win-x64.exe`            | Windows, NSIS                               |
| `OpenInventory-<version>-linux-x86_64.AppImage`  | Linux                                       |
| `OpenInventory-<version>-mac-arm64.dmg`, `-x64`  | macOS, by hand                              |
| `latest.yml`, `latest-linux.yml`, `latest-mac.yml` | The Electron versions                     |
| `latest.json`                                    | This app                                    |

`packaging/update-manifests.mjs` writes the last two rows from the first three. Keep the `.yml`
files in every release for as long as anyone may still run Electron: an app that was off for a year
reads the newest release, not the first Tauri one.

**Windows.** electron-builder filed the app under
`HKCU\Software\...\Uninstall\4992a1eb-eb22-553e-9dd4-938504c955f7`, a GUID it makes from the app id,
in `%LOCALAPPDATA%\Programs\openinventory`. Tauri files its app under `OpenInventory` in
`%LOCALAPPDATA%\OpenInventory`. The two do not know about each other, so `installer/hooks.nsh` runs
the old uninstaller first. It keeps the user's data. The hook also understands the arguments
electron-updater passes, so an update asks nothing. A taskbar pin of the old app is lost.

**Linux.** electron-updater deletes the old AppImage and puts the new one next to it, under its own
name when the old name had a version in it. It then runs the new one, even when the user only quit.
The app sees that and ends without opening.

**macOS.** The old app says a version is available and opens the release page. The new app has the
same bundle id and name, so dragging it to Applications replaces the old one.

## Updates of this app

Tauri only installs an update signed with the owner's key. This key is not a code signing
certificate and costs nothing. The app looks for updates only when its build had the public key.

1. On your own machine: `npx @tauri-apps/cli@2.13.1 signer generate --write-keys ~/.tauri/openinventory.key`
2. Back up the key and its password. Without them no installed app can ever be updated again.
3. In the repository's Actions settings, add the secrets `TAURI_SIGNING_PRIVATE_KEY` (the content of
   the key file) and `TAURI_SIGNING_PRIVATE_KEY_PASSWORD`.
4. Add the variable `UPDATER_PUBLIC_KEY` (the content of `openinventory.key.pub`).

Do this before the first Tauri release. People who install one built without the key have to
download the next version by hand.

## The release workflow

`release.yml` still builds Electron. When the switch is made, its `verify` job should also run the
Rust checks, and its `build` job becomes the jobs below. `prepare`, `publish` and `discard-draft`
stay, with `publish` waiting for `manifests`.

```yaml
web: # as in desktop.yml
build:
  needs: [prepare, web]
  strategy:
    matrix:
      include:
        - { os: macos-latest, target: aarch64-apple-darwin, bundles: dmg, name: mac-arm64.dmg }
        - { os: macos-latest, target: x86_64-apple-darwin, bundles: dmg, name: mac-x64.dmg }
        - { os: windows-latest, target: x86_64-pc-windows-msvc, bundles: nsis, name: win-x64.exe }
        - { os: ubuntu-22.04, target: x86_64-unknown-linux-gnu, bundles: appimage, name: linux-x86_64.AppImage }
  runs-on: ${{ matrix.os }}
  env:
    VERSION: ${{ needs.prepare.outputs.version }}
    UPDATER_PUBLIC_KEY: ${{ vars.UPDATER_PUBLIC_KEY }}
    TAURI_SIGNING_PRIVATE_KEY: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY }}
    TAURI_SIGNING_PRIVATE_KEY_PASSWORD: ${{ secrets.TAURI_SIGNING_PRIVATE_KEY_PASSWORD }}
  steps:
    # Checkout, Node, Linux packages, web artifact: as in desktop.yml.
    - run: rustup target add ${{ matrix.target }}
    - shell: bash
      working-directory: crates/desktop
      run: |
        node packaging/bundle-config.mjs "$VERSION" > "$RUNNER_TEMP/bundle.json"
        npx --yes @tauri-apps/cli@2.13.1 build --ci --target ${{ matrix.target }} \
          --bundles ${{ matrix.bundles }} --config "$RUNNER_TEMP/bundle.json" -- --locked
    - shell: bash
      run: |
        mkdir release
        for file in target/${{ matrix.target }}/release/bundle/${{ matrix.bundles }}/*; do
          case "$file" in
            *.sig) cp "$file" "release/OpenInventory-$VERSION-${{ matrix.name }}.sig" ;;
            *.dmg | *.exe | *.AppImage) cp "$file" "release/OpenInventory-$VERSION-${{ matrix.name }}" ;;
          esac
        done
    - uses: actions/upload-artifact@v4
      with: { name: "release-${{ matrix.name }}", path: release }
manifests:
  needs: [prepare, build]
  runs-on: ubuntu-latest
  env:
    VERSION: ${{ needs.prepare.outputs.version }}
    GH_TOKEN: ${{ secrets.GITHUB_TOKEN }}
  steps:
    - uses: actions/checkout@v7
    - uses: actions/download-artifact@v4
      with: { pattern: "release-*", path: release, merge-multiple: true }
    - run: node crates/desktop/packaging/update-manifests.mjs release "$VERSION"
    - run: find release -type f ! -name '*.sig' -exec gh release upload "v$VERSION" {} +
```

## Not proven

- The release jobs above have not run.
- An update from one Tauri version to the next. CI only proves that a signed build is made.
- The Windows installer is not code signed, as today. SmartScreen may treat the new file
  differently from the old one.
- Windows 10 without WebView2: the installer downloads it. The CI machine has it already.
- Linux systems other than Ubuntu, and Wayland.

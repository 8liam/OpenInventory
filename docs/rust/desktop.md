# Packages, updates and releases

How the Rust app is packed, how it replaces the installed Electron versions, and how it updates itself.
Which data it opens then, and how it starts and ends, is in [desktop-shell.md](desktop-shell.md).
`electron-builder.yml`, `electron/updater.ts` and `release.yml` are what this follows.

## Packages

Each release has the names electron-builder gave, so links and updaters keep working:

| File | For |
| --- | --- |
| `OpenInventory-<version>-win-x64.exe` | Windows, one click, for the current user |
| `OpenInventory-<version>-linux-x86_64.AppImage` | Linux |
| `OpenInventory-<version>-mac-arm64.dmg`, `-x64.dmg`, and the same as `.zip` | macOS 13 or newer, signed ad hoc |
| `latest.yml`, `latest-linux.yml`, `latest-mac.yml` | The updaters, of the Electron versions and of this app |

`crates/ui/packaging/` makes them with the tools of each system: `makensis`, `mksquashfs`, `hdiutil` and
`ditto`. A packager like cargo-packager was the other choice. It files the Windows app under its own registry
key and in its own folder, so its template would have had to be replaced, and that template is the
larger part of what is here. electron-builder can pack a folder that is not Electron, but it would keep
Node and its own npm packages in the release of an app that has neither.

| File | Does |
| --- | --- |
| `windows/installer.nsi` | The installer and the uninstaller |
| `linux/build.sh` | The Linux program, in a container with an old C library (glibc 2.28) |
| `linux/package.sh`, `linux/AppRun` | The AppImage. Its runtime is downloaded and checked against a sum |
| `macos/package.sh` | The app, the dmg and the zip |
| `notices.sh` | `CREDITS.md`, `LICENSE`, `NOTICE` and `licenses/` for each package. Fails for a font without a licence |
| `about.toml`, `about.hbs` | The licences of the crates, which cargo-about writes to `licenses/rust-crates.html`. A licence that is not on the list stops the build |
| `update-manifests.mjs` | The three `.yml` files |
| `tests/` | The manifests read by electron-updater, and the updates from Electron on Windows and Linux |

The icon and the version of the Windows program come from `crates/ui/build.rs`.

### Release profile

Measured on CI, Linux x64. Start is from the command to the window, the middle of 15. The Storage rows are
the middle of three runs of `pictures --measure`.

| | thin LTO, `opt-level` 3 | fat LTO, 3 (chosen) | fat LTO, `s` |
| --- | ---: | ---: | ---: |
| Program | 50.2 MB | 45.6 MB | 33.2 MB |
| Compressed with xz | 13.8 MB | 13.3 MB | 10.3 MB |
| Start | 190 ms | 191 ms | 196 ms |
| Storage opens | 80 ms | 78 ms | 98 ms |
| Storage as cards | 43 ms | 47 ms | 89 ms |
| Build | 7 min 26 s | 11 min 43 s | 9 min 6 s |

`s` saves 3 MB of download and draws the largest view half as fast.

## Taking over from Electron

An installed Electron app reads the manifest of the newest GitHub release, downloads the package, checks
its sha512 and starts it. Every release has to have the three `.yml` files for as long as somebody may
still have an Electron version: one that was off for a year goes straight to the newest release.

**Windows.** electron-updater starts the installer with `--updated /S` when the app was closed, or with
`--updated --force-run` after "Restart now". Ours understands both. It uses electron-builder's folder
(`%LOCALAPPDATA%\Programs\openinventory`), its registry keys and its file names. So there is one entry in
Windows' list of apps, and shortcuts and taskbar pins keep working. In order, it

1. waits for the app to end. An update waits 30 seconds before it asks the app to close, and 20 more
   before it forces it;
2. unpacks beside the old version;
3. gives up when Windows is shutting down, because it would be stopped half way;
4. lets the old version's uninstaller remove it, with the arguments that keep data and shortcuts;
5. moves the new version into place.

Our uninstaller takes the same arguments, so an Electron installer can replace this app again.

**Linux.** electron-updater deletes the old AppImage and puts the new one beside it, under its own name
when the old name had a version in it. After a normal quit it then starts the new file with
`APPIMAGE_EXIT_AFTER_INSTALL=true` and waits for it. `AppRun` ends at once in that case. It also drops all
arguments, because menu entries made for the Electron version pass `--no-sandbox`.

**macOS.** The Electron app opens the release page. The new app has the same name and bundle id, so
dragging it to Applications replaces the old one.

## Updates of this app

`crates/ui/src/updates/` checks at the start and every six hours, in a packaged app only: a build with
`OPENINVENTORY_VERSION` set, and on Linux one that runs as an AppImage. A build with the made-up accounts
(the `fixture` feature) never checks. The first check is made once the app is open, so not while it waits for
the Electron version to quit.

- Windows and Linux download the package, check it, and ask "Restart now" or "Later". After "Later" it is
  installed when the app ends. macOS asks whether to open the download page.
- An update is installed after the server has stopped and the locks on the data are free. After "Restart
  now" the new version starts when the old process has ended.
- A check that fails is logged, and the next one is six hours later.
- Only one question is open at a time.

What is checked, in this order:

- Every address, also after a redirect, is HTTPS on `github.com` or one of the two hosts GitHub keeps
  release files on.
- The manifest has at most 64 KB and only the plain lines both writers make. The version is three numbers
  and newer than this one. The file name starts with `OpenInventory-` and has nothing but letters, digits,
  dots, dashes and underscores.
- The package has exactly the size and the sha512 of the manifest, right after the download and again
  right before it is installed. On Linux the second check is of the bytes that are put in place.
- The download folder is `openinventory-updater` in the user's cache folder. On Linux it is open to the
  user only. On Windows it is in `AppData\Local`, which other users cannot write to.

**There is no signature.** Whoever can publish a release in this repository can give every user a
program to run. That was so with the Electron app. The sha512 finds a broken download, but it comes from
the same place as the package, so it does not help against somebody who can change both. A signature
would: the app has a public key, the private one is not on GitHub, and a stolen GitHub account or a
changed workflow could no longer ship an update. The costs are a key that must never be lost (without it no installed
app can update) and a release that needs the person who has it. It has to be decided before
the first Rust release or added in a later one, whose users are then the first to be protected. Signing
certificates for Windows and macOS are something else. They stop the warnings on the first start.

## Try the packages

`release-rust.yml` builds everything, tries it and publishes nothing. Start it by hand under Actions once
it is on the default branch, with a version above the newest release. The packages are the artifact
`release`. `takeover-windows` and `takeover-linux` install the last Electron release, use it with a made-up
account, a watched item and settings, let it find and install the new version, once as it quits and once
with "Restart now", and look for all of that in the new one. `macos` does the same without the installing.
The data is in `crates/ui/tests/app/data.mjs`. Their pictures are artifacts too.

## Swap the release workflow

Do this in the pull request that removes the TypeScript, or in one before it.

1. Replace `release.yml` with `release-rust.yml`, renamed to `release.yml`. One of them has to go: two
   workflows on the same tag would make two releases.
2. Replace its trigger, and take the version from the tag:

   ```yaml
   on:
     push:
       tags: ["v[0-9]+.[0-9]+.[0-9]+"]
   concurrency:
     group: release
     cancel-in-progress: false
   ```

   GitHub has no function that cuts the `v` off, so each job that uses the version starts with this step
   in place of the line in `env`:

   ```yaml
   - run: echo "OPENINVENTORY_VERSION=${GITHUB_REF_NAME#v}" >> "$GITHUB_ENV"
   ```

3. Add the `check` and `ui-test` jobs of `rust.yml` and let `notices` wait for them, as `verify` does now.
4. Let the last job publish. It replaces `prepare`, `publish` and `discard-draft`: the draft is made only
   when all packages are there and tried, so there is nothing to throw away when a build fails.

   ```yaml
   release-files:
     needs: [linux, windows-installer, macos, takeover-linux, takeover-windows]
     permissions:
       contents: write
     # The steps that are there, and then:
       - env:
           GH_TOKEN: ${{ github.token }}
           GH_REPO: ${{ github.repository }}
         run: |
           gh release create "$GITHUB_REF_NAME" --draft --generate-notes --verify-tag --title "$GITHUB_REF_NAME" release/*
           gh release edit "$GITHUB_REF_NAME" --draft=false --latest
   ```

5. `ELECTRON_RELEASE` stays at the last release with Electron. Keep the two takeover jobs for as long as
   Electron versions may be updated.

A tag is then all it takes, as today.

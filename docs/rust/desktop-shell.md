# Starting, quitting and the Electron app

The GPUI app takes the place of the Electron one on machines that have it. This is what happens around
the pages: which data it opens, what it takes over, and how it starts and ends. The pages are in
[ui.md](ui.md).

## The data folder

The app opens the Electron app's folder where it is. Nothing is copied, and the database and the saved
logins keep their format, so somebody can go back to the old app.

| System | Folder |
| --- | --- |
| macOS | `~/Library/Application Support/openinventory/data` |
| Windows | `%APPDATA%\openinventory\data` |
| Linux | `$XDG_CONFIG_HOME/openinventory/data`, or `~/.config/openinventory/data` |

`OPENINVENTORY_DATA_DIR` still wins. With another folder in it, the app has nothing to do with the
Electron app: it takes no settings from it and may run beside it. The other variables of the web server
that set its address and its password have no effect here.

The window signs in to its own server. Each start of the app makes a new random password for it, which only
the app's memory holds, and a server that is started again keeps it. The server checks the host as well.

`src/electron/mod.rs` finds the folder and `src/app/world.rs` decides.

## Old settings

The React app kept its choices in `localStorage`, which Chromium stores in `Local Storage/leveldb`. The
first start copies them into `app-settings.json` in the data folder, under the same keys:

| Key | What it is |
| --- | --- |
| `openinventory:settings` | Theme, palette, currency, marketplace, thresholds and the rest |
| `openinventory.itemView` | List or grid |
| `openinventory:selected-account` | The account in view |
| `openinventory:organiser-rules:<steamId>` | The rules of the organiser, for each account |
| `openinventory:organiser-rules` | The same from before there were several accounts |

- The files are copied to a temporary folder and read there. Chromium's own are never written.
- `localStorage` belongs to an address with a port in it, and `server-port.json` has the port. Versions before
  0.10.1 took another port at every start, so what they stored cannot be told apart and is left alone.
- `openinventory:electron-import` marks that it is done. It is saved in the same file and the same write as the
  values, so there is never one without the other.
- A value that `app-settings.json` has already stays. Only missing keys are filled in.
- Without a store nothing is marked. When the store is locked or damaged, or the port is not known, the app
  starts without the old settings, logs why, and tries again at the next start.
- `app-settings.json` is written to a temporary file first and then renamed. A file that cannot be read is
  logged and kept as `app-settings.json.damaged`, and the app starts with the defaults. The old settings are
  not brought over again then, because the lost ones were newer.

`src/electron/storage.rs` reads the store and `StoredSettings::bring_over` keeps what it finds.

## Two apps at once

Both apps on one folder would sign in to the same Steam accounts. CS2 lets an account be in one place, so
they would throw each other out, and a move that both carry on would move items twice.

Chromium has a lock for this in the Electron app's folder, and the GPUI app takes the same one
(`src/electron/lock_unix.rs`, `lock_windows.rs`):

- The old app runs first: the new one waits. After three seconds it asks to quit the old one, and it opens by
  itself when that has happened. The three seconds are for the updater, which starts the new app while the
  old one still quits.
- The new app runs first: the old one quits by itself, as at any second start of it. On macOS and Linux the new
  app's window then comes forward. On Windows the old app tells nobody, so nothing is seen.

On macOS and Linux the lock names a process, and a socket answers for it. When nobody answers, the lock still
counts if that process runs on this computer and its program is called OpenInventory. Otherwise it was left by
a crash and goes away.

The new app has a lock of its own too, `app.lock` in the data folder. The system lets go of it when the process
ends, however it ends. A second start finds the first in `app.port`, asks it to come forward, and ends.

## When something fails

There is one window for messages, `components/notice.rs`. GPUI's own message boxes need a window they belong
to, and Linux has none of them.

- The start fails: "OpenInventory could not start its local server." with the reason. The app quits when the
  message is closed.
- The server dies later: it is started again on the same port, up to three times, half a second apart. After a
  minute without trouble the count starts over. The window shows that the connection is gone meanwhile. When it
  does not help, a message says so and the app quits. `platform/supervisor.rs` is `server-supervisor.ts`.

The log goes to stderr, like the Electron app's. It never holds a token.

## Start and end

`app/launch.rs` has the order: own lock, old app's lock, window, old settings, server, pages. The window is
1360 by 900, or as large as the first display has room for beside its taskbar. It is dark until the server
answers. The updater starts in `on_serving` in `src/app.rs`, which is
called once, when the pages are up. [desktop.md](desktop.md) has the updates and the packages.

The app quits when its last window is closed, on a Mac too, as the Electron app does. So there is never an app in
the Dock without a window. It also quits on SIGTERM and SIGINT, and stops the server first each time.

## Menu and keys

Windows and Linux show no menu. The keys work there all the same.

| Entry | macOS | Windows, Linux |
| --- | --- | --- |
| Quit | Cmd+Q | Ctrl+Q on Linux. Windows has Alt+F4 |
| Close Window | Cmd+W | Ctrl+W |
| Minimize | Cmd+M | Ctrl+M |
| Zoom (the window) | In the menu | |
| Toggle Full Screen | Ctrl+Cmd+F | F11 |
| Hide, Hide Others | Cmd+H, Cmd+Alt+H | |
| Show All, Services | In the menu | |
| Undo, Redo, Cut, Copy, Paste, Select All | As usual | As usual |

Electron's default menu had more, which is left out:

- Actual Size, Zoom In and Zoom Out, because GPUI cannot scale a window's content.
- Reload, Force Reload and the developer tools, which belong to a browser.
- Paste and Match Style, Delete, Substitutions and Speech. The fields hold plain text.
- The About panel and Bring All to Front.

## Check it against the real Electron app

`crates/ui/tests/app/handover.mjs` downloads nothing itself. It gets the released Electron app and the new
one, and goes through all of the above: settings in Chromium's own store, a login that is made up, a database
with something in it, both orders of starting, quitting, and going back. `rust.yml` runs it on the three
systems and uploads pictures of the windows. `release-rust.yml` runs it with the packaged Mac app. The login is
of no use: the script points the address of Steam's directory at the machine itself first. It uses the real folder of whoever runs it, so it refuses to run outside CI.

# Credits

The Rust version of OpenInventory replaces several specialist libraries with its own code. That code
was written by reading theirs and testing against their output. These are the people who did the
work first.

| Library | Authors | What we learned from it | Licence |
| --- | --- | --- | --- |
| [steam-session](https://github.com/DoctorMcKay/node-steam-session) | Alex Corn (DoctorMcKay) | QR sign-in and tokens | [MIT](licenses/steam-session.txt) |
| [steam-user](https://github.com/DoctorMcKay/node-steam-user) | Alex Corn (DoctorMcKay) | Steam connection, logon and web cookies | [MIT](licenses/steam-user.txt) |
| [globaloffensive](https://github.com/DoctorMcKay/node-globaloffensive) | Alex Corn (DoctorMcKay) | CS2 Game Coordinator, items and storage units | [MIT](licenses/globaloffensive.txt) |
| [qrcode](https://github.com/soldair/node-qrcode) | Ryan Day, Vincenzo Greco, Linus Unnebäck | QR code layout and SVG output | [MIT](licenses/qrcode.txt) |
| [Lucide](https://github.com/lucide-icons/lucide) | Lucide contributors, and Cole Bemis for Feather | The icons, used unchanged | [ISC and MIT](licenses/lucide.txt) |

The app itself is made with these:

| Part | Authors | What it does | Licence |
| --- | --- | --- | --- |
| [GPUI](https://github.com/zed-industries/gpui) | Zed Industries | Windows, layout and drawing | [Apache 2.0](licenses/gpui.txt) |
| [gpui-base](https://github.com/longbridge/gpui-kit) | Longbridge | Editing in the text fields: selection, undo, input methods | [Apache 2.0](licenses/gpui-base.txt) |
| [rusty-leveldb](https://github.com/dermesser/leveldb-rs) | Lewin Bormann | Reads the settings of the Electron version | [MIT](licenses/rusty-leveldb.txt) |
| [Inter](https://github.com/rsms/inter) | The Inter Project Authors | The interface font, cut down to the characters in use | [OFL 1.1](licenses/inter.txt) |
| [JetBrains Mono](https://github.com/JetBrains/JetBrainsMono) | The JetBrains Mono Project Authors | Numbers, cut down in the same way | [OFL 1.1](licenses/jetbrains-mono.txt) |
| [Newsreader](https://github.com/productiontype/Newsreader) | The Newsreader Project Authors | The total value, cut down in the same way | [OFL 1.1](licenses/newsreader.txt) |

The AppImage for Linux starts with the [AppImage runtime](https://github.com/AppImage/type2-runtime)
(MIT) and brings three libraries of [xkbcommon](https://github.com/xkbcommon/libxkbcommon) and
[xcb](https://xcb.freedesktop.org) (MIT). Their licences are in the AppImage. Every package has the
licences of the Rust crates in `licenses/rust-crates.html`.

The Steam message definitions come from
[steam-vent](https://codeberg.org/steam-vent/steam-vent) by Robin Appelman (MIT), which the Rust
version uses as a dependency.

None of these authors are involved with OpenInventory or endorse it.

The full licence of each library is in [`licenses/`](licenses). Keep that folder and this file with
any copy of the app, including installers.

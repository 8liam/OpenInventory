# The GPUI app

`crates/ui` (`oi-ui`) is the app for the desktop and the browser. So far it has the frame (sidebar,
phone header and tabs, account switcher, banners) and the Dashboard. The other pages say that they
are not ported.

## Why plain GPUI

The choice was between `gpui` alone, `gpui-base` and `gpui-kit`. This crate uses `gpui` and
`gpui_platform` 0.3.0 and nothing on top:

- The design is our own: colours, radii, type sizes and the switcher all come from the React app.
  A kit's button would have to be restyled in every part, and its theme kept in step with ours.
- The Dashboard needs no text field. That is the hard part a kit would bring, so look at
  `gpui-base` again when a page with a search field is ported.
- A kit adds to a WebAssembly file that every visitor downloads.

## How to run it

```sh
cargo run -p oi-ui                          # desktop, on your own data folder
OPENINVENTORY_DATA_DIR=$(mktemp -d) \
  cargo run -p oi-ui --features fixture -- --fixture fixtures/parity --scenario main

cd crates/ui && trunk build --release       # browser, into crates/ui/dist
OPENINVENTORY_WEB_DIR=crates/ui/dist cargo run -p oi-server
```

The web build has one thread. It works on stable Rust and needs no cross-origin isolation headers.
The browser needs WebGPU or WebGL 2.

The desktop app opens the same database and saved logins as the server. Do not run both on one data
folder.

## Where things are

| Folder | What is in it |
| --- | --- |
| `src/app.rs` | Fonts, host, key bindings and the window: what both targets do at the start |
| `src/desktop.rs`, `src/browser.rs` | How each target starts |
| `src/platform/` | The `Host` trait and its two implementations. The only code that knows the target |
| `src/state/` | `AppState` (snapshot, settings, account in view), `Remote<T>` (data of a page), refresh |
| `src/theme/` | Palette tokens as GPUI colours, and the type scale |
| `src/components/` | One file per component, or a folder when it has its own config or logic |
| `src/pages/` | One entity per page |
| `tests/headless/` | The app on the fixture server, without a screen |
| `tools/build-fonts.py` | Makes the font files |

## Patterns for the next page

- A page is an entity. The shell makes it when the page opens and drops it for another account, so
  a page never resets itself.
- Get data through `Remote<T>`. Call `sync` with the path and `AppState::revision` whenever either
  may have changed. It caches, retries and reports stale data to the banner.
- Everything without a choice to remember is a function that returns an element. Make an entity only
  for state (`HistoryPanel`, `BreakdownPanel`, `AccountSwitcher`).
- Take colours from `colors(cx)`, sizes from `TypeScale`, words from `oi_core::copy`.
- Put every word the user reads through `components::text`. Tests find it by what it says.
- Use `pressable`, `small_button`, `primary_button` and `pill` for anything that can be pressed.
  They set the role, the name, the focus ring and the place in the tab order.
- There are no media queries. Ask `Viewport::of(window)`, whose breakpoints are Tailwind's.
- GPUI rounds a line's height to whole pixels and has no letter spacing. `spaced` places each
  letter, for titles and the large figure.
- Never use a picture's own address. `/api/image?url=` fetches it, because a canvas may only read
  pixels from its own origin and Steam's image hosts do not allow others.
- A mouse and a finger both arrive as clicks. A finger never hovers, so what hovering shows needs a
  tap as well.

## Tests

`cargo test -p oi-ui --features fixture` starts the real server on the fixture and draws the app
with GPUI's test window. `Screen` in `tests/headless/harness.rs` finds text, clicks and resizes.
Its fonts have made-up widths, so check positions against each other and not to the pixel.

CI also takes pictures (`scripts/gpui/`). `shots.ts` puts each state next to the React app's,
`phone.ts` drives a touch screen, `measure.ts` times the first picture. The artifact is called
`ui-web-pictures`.

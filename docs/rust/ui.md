# The GPUI app

`crates/ui` (`oi-ui`) is the desktop app. So far it has the frame (sidebar, header and tabs of a
narrow window, account switcher, banners) and the Dashboard. The other pages say that they are not
ported.

## Why plain GPUI

The choice was between `gpui` alone, `gpui-base` and `gpui-kit`. This crate uses `gpui` and
`gpui_platform` 0.3.0 and nothing on top:

- The design is our own: colours, radii, type sizes and the switcher all come from the React app.
  A kit's button would have to be restyled in every part, and its theme kept in step with ours.
- The Dashboard needs no text field. That is the hard part a kit would bring, so look at
  `gpui-base` again when a page with a search field is ported.

## How to run it

```sh
cargo run -p oi-ui                          # on your own data folder
OPENINVENTORY_DATA_DIR=$(mktemp -d) \
  cargo run -p oi-ui --features fixture -- --fixture fixtures/parity --scenario main
```

On Linux it needs the development files of fontconfig, Wayland, xkbcommon-x11 and X11-xcb. The
`ui-test` job in `rust.yml` has the package names for Ubuntu.

The app runs the server in its own process, on a free loopback port, and opens the same database and
saved logins as the standalone server. Do not run both on one data folder.

## Where things are

| Folder | What is in it |
| --- | --- |
| `src/app.rs` | Starts the server, the fonts, the key bindings and the window |
| `src/platform/` | What comes from outside: requests, the live connection, stored choices, item pictures. Behind the `Host` trait, which the tests implement too |
| `src/state/` | `AppState` (snapshot, settings, account in view), `Remote<T>` (data of a page), refresh |
| `src/theme/` | Palette tokens as GPUI colours, and the type scale |
| `src/components/` | One file per component, or a folder when it has its own config or logic |
| `src/pages/` | One entity per page |
| `tests/support/` | The app in a window without a screen, on the fixture server |
| `tests/headless/` | The tests that use it |
| `examples/pictures/` | The tool that takes pictures of every state |
| `tools/` | Scripts that make the font files: `build-fonts.py` the app's, `stand-in-fonts.py` the ones for comparing |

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
- Show item pictures with `ItemThumb`. The app fetches them itself (`platform/picture_file.rs`), only
  from the hosts item data names, without following redirects.
- The window can be as narrow as 390 pixels, so every page needs its narrow layout too.

## Tests

`cargo test -p oi-ui --features fixture` starts the real server on the fixture and draws the app
with GPUI's test window. `Screen` in `tests/support/mod.rs` finds text, clicks and resizes.
Its fonts have made-up widths, so check positions against each other and not to the pixel.

CI runs them on Linux, Windows and macOS.

## Pictures

`examples/pictures` draws the app into image files, with real text and without a screen or a graphics
card. It uses the same `Screen` as the tests. The `ui-pictures` job runs it on Linux and uploads the
artifact `ui-pictures`:

- `<state>.<width>.<theme>.png` is the app. Its fonts are the ones the reference pictures ended up
  with (DejaVu and Liberation), so what differs is the layout.
- `compared/` has the React app, ours, and ours faded with the differences in red, side by side.
- `report.md` lists the share of pixels that differ, the largest first. It is in the job's summary too.
  Text is smoothed differently, so no page reaches zero.
- `own-fonts/` has the Dashboard with the fonts the app ships.

To add a state, add an entry to `STATES` in `examples/pictures/states.rs`:

```rust
State {
    name: "items-search",
    route: Route::Items,
    widths: ENDS,
    prepare: |screen| screen.click("Search"),
    ..BASE
},
```

The name has to be one from `scripts/parity/shots/states/`, because that is how the React picture is
found; CI takes that one by itself. `scenario`, `account` and `answers` choose the data, `full` makes
the window tall enough for the whole page, and `prepare` clicks, hovers and presses keys through
`Screen`.

```sh
cargo run -p oi-ui --features fixture --example pictures -- --out pictures --only items-search
```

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
  `gpui-base` again before writing one. Version 0.13.0 has fields, dialogs, selects and a virtual list
  without a look of their own, but it pins `gpui` to 0.3.16, so taking it means moving off 0.3.0 first.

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

## Port a page

The steps, in the order that keeps the app running:

1. Read the React page in `src/routes/<page>.tsx` and list its components. Compare them with
   [the shared parts](#shared-parts): some exist here, others are still to be written.
2. Look for the logic in `crates/core` before writing any. Types, sorting, filters, number formats and
   every word on the page (`oi_core::copy`) are ported already.
3. Add `src/pages/<page>.rs` with one entity, `pub struct ItemsPage`, and a skeleton of the page.
4. Let the shell open it. `Shell` in `components/app_shell/view.rs` has one field for one page,
   `dashboard: Option<(Scope, Entity<DashboardPage>)>`. The second page has to turn that into an enum
   with a variant per page. `sync_page` makes the page, and `page` draws it in place of the
   `not_ported` card.
5. Add its states to the pictures, compare, and write the headless tests.

`Route`, the sidebar, the tabs and their icons know all eight pages already. A route has no parameters,
so a link that opens Items with a search, as the React app has, needs a place for that in `AppState`.

A new icon is an SVG in `assets/icons/` and a line in `drawings!` in `src/assets.rs`.

## Files of a component

A component is one file while it fits in one. When it has its own numbers or logic it is a folder:

```
components/account_switcher/
  mod.rs       # what others may use
  view.rs      # what is drawn, and the entity if there is one
  config.rs    # sizes, labels, keys
  options.rs   # logic without GPUI, with its unit tests
```

Keep files under about 300 lines. Clippy refuses `unwrap`, `expect` and `panic!` outside tests.

Make an entity only for something that has to be remembered, like a hovered slice or an open tab:
`HistoryPanel`, `BreakdownPanel`, `AccountSwitcher`. Everything else is a function that takes `cx: &App`
and returns an element. The words come from `oi_core::copy`, the colours from `colors(cx)`, the sizes
from `TypeScale`.

## State and fetching

`AppState` has what every page shares: the live snapshot, the settings, the account in view, the route.
There is one, and a page watches it with `cx.observe`. It can read the settings but has no way to
change them yet; the Settings page needs a method like `select_account`, which stores through
`Host::write_stored`.

A page gets its data through `Remote<T>`, where `T` is the answer's type from `oi_core`:

```rust
let remote = cx.new(|cx| Remote::<Dashboard>::new(app.clone(), cx));
let watches = [
    cx.observe(&app, |this, _, cx| {
        this.sync(cx); // the path or the revision may have changed
        cx.notify();
    }),
    cx.observe(&remote, |_, _, cx| cx.notify()),
];
```

`sync` calls `remote.sync(app.scoped_path(&path), app.revision(), cx)`. `Remote` then decides when to
fetch: at once for a new path, a little later for a new revision, not at all while the window is
hidden. It caches, tries again after a dropped connection, and reports old data to the stale banner.
Call `sync` once in `new` too, because `observe` says nothing about the present.

Draw from `remote.read(cx).data(cx)`: `Loading` is the skeleton, `Error` is `load_error` with
`Remote::retry`, `Ready` is the page. The shell makes a new page for another account, so a page never
resets its own choices.

To ask the server to do something, see `state/actions.rs`: `post`, a state for "running" and "failed",
and the outcome arrives with the next snapshot. Keep the `Task` of `cx.spawn` in a field when it should
end with the page, because dropping a task cancels it. `detach` is for work that has to finish.

A view draws again only after `cx.notify()`. A change that does not show up is nearly always a missing `notify` or a missing
`observe`.

## Tables and long lists

`components/holdings.rs` is the only table so far. It is for ten rows: it measures every cell to set the
column widths, and draws every row. Take its look from there and not its method.

Items, Storage and the Watchlist need the counterpart of the React app's `DataTable`: sortable headings,
a checkbox column, rows of one height, and a compact layout with a sort menu when the required columns
do not fit. Build it once, as a component, on these:

- `gpui::uniform_list(id, count, cx.processor(|this, range, window, cx| ...))` draws only the rows in
  view, and measures only the first one. Give it `.h_full()` or `.flex_1()` inside a parent whose
  height is limited, or every row counts as in view.
- `UniformListScrollHandle` with `.track_scroll(&handle)` to scroll from code, for example to the top
  after a new filter. Keep the handle in the entity.
- `gpui::list(ListState, ...)` is for rows of different heights, such as the narrow layout. It has to be
  told with `splice` or `reset` when rows change.
- The card grid is a `uniform_list` too, with a row of cards per entry.
- Fixed column widths or shares. The width of the page is known without measuring:
  `Viewport::of(window).content_width()`. For anything narrower than the page there is
  `gpui::container_query`.

Sort and filter when the data or the choice changes and keep the result in the entity. `render` runs
for every hover.

## Lists that open, menus and dialogs

`components/account_switcher/view.rs` is the example to copy for everything that opens at a button. What
it does, and why:

- `deferred(...)` draws the list after the page, so nothing covers it and no scroll area cuts it off.
- `anchored()` with `snap_to_window_with_margin` keeps it inside the window.
- `.occlude()` keeps the pointer from what is behind it.
- `.on_mouse_down_out(...)` closes it. The press on the button itself is outside too, so a button that
  toggles would close and open again. Test a second press on the button.
- `track_focus(&handle)` and `window.focus(&handle, cx)` on opening send the keys to the list.
  `on_key_down` handles arrows, Home, End, Enter, Space and Escape.

The first page that needs a second one of these (the sort menu, or a setting) should take a `Select`
out of the switcher, with the entries, the current one and what happens on a choice as its parameters.

Nobody has written a dialog. The React app has four: add account, confirm something dangerous, inspect
an item, play a highlight. GPUI has none ready, so it has to be a component of its own with all of
this:

- A `deferred` layer over the whole window with a higher `with_priority` than the lists, a backdrop that
  occludes, and the card on it with `Role::Dialog`. Let the shell draw it: its box is the window,
  and a page's is not.
- Focus goes in when it opens and back to where it was when it closes: keep `window.focused(cx)`.
- Tab has to stay inside. GPUI has no focus trap, and the shell's Tab goes through the whole window.
  Give the dialog a key context and its own handlers for `FocusNext` and `FocusPrevious`.
- Escape closes it, unless something is on its way that cannot be undone.

## Text fields and focus

There is no text field. Items, Storage, the Watchlist, the Trade-up finder and the sign-in all need one,
so write it before those pages, on its own and with its own tests.

`examples/input.rs` in the `gpui` 0.3.0 sources is a working single line. It implements
`EntityInputHandler`, which is how the system's input methods, dead keys and the emoji picker reach a
field, and an element that paints the text, the selection and the caret. It leaves out what a real
field needs: scrolling when the text is wider than the box, undo, moving by words, a caret that blinks,
a placeholder in our style, and hidden characters for passwords and codes. It binds `cmd` keys only;
Windows and Linux need `ctrl`. Offsets come in as UTF-16, and Rust strings are UTF-8.

Do not build one from `on_key_down`. That breaks for everyone who writes with an input method.

What to know about focus:

- `tab_index(0)` makes something reachable with Tab. `pressable` does it for buttons, together with the
  role, the name and the focus ring. Use `pressable`, `small_button`, `primary_button` or `pill` for
  anything that can be pressed.
- GPUI does not move the focus by itself. `bind_keys` in `components/app_shell/view.rs` binds Tab and
  Shift+Tab, and the shell acts on them. Other keys go there too, with a key context when they are
  for one component only.
- `focus_ring` shows only for the keyboard, like `:focus-visible`. Any other clickable `div` has to call
  it itself.
- Enter and Space press a focused element that has `on_click`, when the key is let go and only if the
  focus is still there.
- A disabled button gets `tab_stop(false)` and no click handler.

## Shared parts

Written, in `src/components/`:

| Part | For |
| --- | --- |
| `button`: `pressable`, `small_button`, `primary_button`, `pill`, `focus_ring` | Everything that can be pressed, and toggle chips |
| `text`: `text`, `truncated`, `paragraph`; `spaced_text`: `spaced`, `kicker` | Words. Titles and small capitals have letter spacing |
| `page_header`: `page_title`, `page_header` | The top of a page, with its buttons |
| `panel`: `card`, `panel`, `panel_title` | Cards |
| `icon`: `icon`, `busy_icon` | Drawings, and one that turns |
| `skeleton`: `Skeleton` | Placeholders that pulse together |
| `load_error`: `load_error`, `band`, `retry_button` | A page that failed, and any band with a way out |
| `item_thumb`, `item_label`, `holdings::item_link` | An item's picture, name, and link |
| `bar_list`, `donut_chart`, `value_chart`, `change_line` | Charts. Cases uses the first two again |
| `stale_banner`, `partial_notice`, `sync_error`, `account_status`, `connection_problem`, `status_dot` | The state of the server and the accounts. The shell shows them, so a page does not |

Not written by anybody, with the React component to follow and who needs it:

| Part | In `src/components/` | Pages |
| --- | --- | --- |
| Text field, one line and for numbers | `item-search`, `watchlist-search`, `unit-name` | Items, Storage, Trade-up, Watchlist, sign-in |
| Virtual table with sorting and selection | `data-table` | Items, Storage, Watchlist |
| Virtual grid of item cards | `item-grid`, `item-grid-card` | Items, Storage |
| Select and sort menu | `select` | Items, Storage, Trade-up, Settings |
| Checkbox, with the half-checked state | in `data-table`, `danger-dialog` | Items, Storage, Trade-up |
| Dialog, and the one that confirms | `danger-dialog`, `item-inspect-dialog`, `add-account-dialog` | Items, Storage, Terminals, Settings, sign-in |
| Tooltip | `tooltip` | Items, Storage |
| Segmented control. `BreakdownPanel` has tabs of its own that look like it | `segmented-control`, `view-toggle` | Items, Storage, Settings |
| Chip, and a wrapping row of them. The filters of Cases can use `pill` | `chip`, `chip-row`, `kind-pills` | Items, Storage, Cases |
| Empty state | `empty-state`, `filtered-empty` | Items, Trade-up, Watchlist |
| Bar that rises for a selection | `transfer-bar` | Items, Storage |
| Float bar, stickers and charms on an item | `float-bar`, `item-cell` | Items, Storage |
| Columns per month | `monthly-bars` | Cases |
| Part of a row that opens | `highlight-disclosure` | Items, Storage |

A tooltip needs little: elements with an id have `.tooltip(...)` and `.tooltip_show_delay(...)`. It
opens for the pointer only, while the React one also opens on keyboard focus. The React app has no
toasts, so none are missing: what went wrong stands next to the button that caused it.

## GPUI traps

Layout:

- A plain `div()` is a CSS block, so vertical margins between its children collapse to the larger one.
  In a flex column they add up. Pick `gap` or margins with that in mind.
- A child of a flex row or column does not shrink below its content without `.min_w(px(0.0))` or
  `.min_h(px(0.0))`. Text that should end in an ellipsis and areas that should scroll need it on every
  level up to the one with a size.
- Scrolling needs an id: `.id("list").overflow_y_scroll()`.
- There are no media queries. Ask `Viewport::of(window)`, whose breakpoints are Tailwind's. The window
  can be 390 pixels wide, so every page needs its narrow layout.
- A line's height is rounded to whole pixels, so long columns of text drift one or two pixels from the
  browser's.
- On a Mac the title bar is transparent, and the window's buttons lie on the page's top left corner.
  `LOGO_TOP` and `HEADER_LEFT` leave room for them. Nothing else may go there.

Drawing:

- There is no letter spacing. `spaced` places each letter, and loses kerning.
- Text cannot be selected or copied.
- `Picture` fetches an item's picture once and keeps it by address, size and scheme. Use `ItemThumb` and
  not `img(url)`, which would ask any host the data names. See `platform/picture_file.rs`.
- Pixels for GPUI are BGRA, not RGBA.
- GPUI does not tell the app that the system asks for less motion. Everything that moves has to look at
  `cx.reduce_motion()` anyway, because the tests and pictures turn it on.
- Ids have to be different among siblings. In a list use `("row", index)`; two elements with the same
  id share hover, scroll and focus.

State:

- `cx.notify()` belongs in every handler that changes something.
- Reading an entity inside its own `update` panics. Copy out what you need first.
- An observer runs after the current update has ended, not in the middle of it.

## Tests

`cargo test -p oi-ui --features fixture` starts the real server on the fixture and draws the app
with GPUI's test window. `Screen` in `tests/support/mod.rs` finds text, clicks and resizes.
Without the `fixture` feature there are no tests to run.

To add one, put a function in the file of `tests/headless/` that fits, or a new file with a line in
`main.rs`:

```rust
#[gpui::test]
fn the_breakdown_changes_with_its_tab(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.shows(&["Sticker"]);
    screen.click("Wear");
    screen.shows(&["Factory New"]);
    screen.hides(&["Sticker"]);
}
```

- `Start` chooses the scenario of the fixture, the account, the stored settings and the window's size.
  `Screen::open` waits for the data, `Screen::waiting` stops before the server has answered.
- `screen.open_page(Route::Items)` goes to a page without looking for its link.
- `screen.at("Refresh")` is where a text was drawn. Of several with the same words it is the last one
  drawn. Only text made with `components::text` or `spaced` is found, which is why every word goes
  through them. `named` gives a name to something without words.
- `screen.host` holds what left the app (`posted`, `saved`) and decides what comes back: `answers` can be
  `Failure` or `Never`, `drop_stream` ends the live connection.
- `screen.wait(duration)` moves the clock. Nothing waits for real time.
- A row that a `uniform_list` has not drawn does not exist for a test. Scroll first, or open a taller
  window.

What surprises people:

- The test fonts have made-up widths, so compare positions with each other. Widths of boxes and gaps are
  real and can be checked to the pixel.
- The window's scale is 2, as on most Macs. The pictures use 1.
- The names that `at` looks for exist in debug builds only, so the tests fail with `--release`.
- GPUI's test clock takes work from its own thread only. `TestHost` waits for the server on the spot;
  a host that answers from another thread makes the test panic.

After writing a test, break the code it is about and see it fail.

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

`BASE` is the main account at three widths in light and dark; `EVERY_WIDTH`, `ENDS` and `BOTH` are lists
to choose from. The name has to be one from `scripts/parity/shots/states/`, because that is how the React picture is
found; CI takes that one by itself. `scenario`, `account` and `answers` choose the data, `full` makes
the window tall enough for the whole page, and `prepare` clicks, hovers and presses keys through
`Screen`.

```sh
cargo run -p oi-ui --features fixture --example pictures -- --out pictures --only items-search
```

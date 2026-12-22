# The GPUI app

`crates/ui` (`oi-ui`) is the desktop app. So far it has the frame (sidebar, header and tabs of a
narrow window, account switcher, banners, dialogs), every page of the React app, and the sign-in: the
Dashboard, Items, Storage with its organiser, Cases, Terminals, Trade-up, the Watchlist and the Settings.

## Why plain GPUI, and one library

The app is made with `gpui` and `gpui_platform` 0.3.0. The design is our own: colours, radii, type sizes
and every control come from the React app. The buttons of a kit would have to be restyled in every part,
and its theme kept in step with ours.

The editing in the text fields is the exception. It comes from
[`gpui-base`](https://github.com/longbridge/gpui-kit) 1.1.0 by Longbridge (Apache 2.0):

- A field needs selection, undo, input methods, movement by words, the shortcuts of each system, hidden
  text and scrolling inside the box. `gpui-base` has them with tests. Our own would have started from
  GPUI's `examples/input.rs`, which has about half.
- It draws no frame, so the look stays ours.
- Since 1.0.0 it pins the same `gpui` 0.3.0 as this crate. Version 0.13.0 pinned a fork, which is why it was
  not taken for the Dashboard. The pin also means that `gpui` can only move when `gpui-base` does.

It adds 26 packages to `Cargo.lock`. Most belong to its Markdown view and code editor, which the app does
not use.

Its selects, dialogs and tooltips are not used. Its dialogs want its own root view around the window,
and the lists here had to look and act like the React ones anyway.

When a library is added: a row in `CREDITS.md` and its licence in `licenses/`. The installers have both.

## How to run it

```sh
cargo run -p oi-ui                          # on the data of the installed app
OPENINVENTORY_DATA_DIR=$(mktemp -d) \
  cargo run -p oi-ui --features fixture -- --fixture fixtures/parity --scenario main
```

On Linux it needs the development files of fontconfig, Wayland, xkbcommon-x11 and X11-xcb. The
`ui-test` job in `rust.yml` has the package names for Ubuntu.

The app runs the server in its own process, on a free loopback port, and opens the same database and
saved logins as the standalone server. Do not run both on one data folder.

Which folder that is, and what happens around the pages, is in [desktop-shell.md](desktop-shell.md): the Electron app's
data and settings, a second start, failures, the menu.

## Where things are

| Folder | What is in it |
| --- | --- |
| `src/app.rs`, `src/app/` | Fonts, menu, window and server: how the app starts and ends |
| `src/electron/` | What the Electron app left: its folder, its lock and its settings |
| `src/keys.rs` | Which key is which action |
| `src/platform/` | What comes from outside: requests, the live connection, stored choices, item pictures. Behind the `Host` trait, which the tests implement too |
| `src/state/` | `AppState` (snapshot, settings, account in view), `Remote<T>` (data of a page), refresh |
| `src/theme/` | Palette tokens as GPUI colours, and the type scale |
| `src/components/` | One file per component, or a folder when it has its own config or logic |
| `src/pages/` | One entity per page |
| `tests/support/` | The app in a window without a screen, on the fixture server |
| `tests/headless/` | The tests that use it |
| `tests/app/` | Moves from the released Electron app to this one, on CI |
| `examples/pictures/` | The tool that takes pictures of every state |
| `tools/` | Scripts that make the font files: `build-fonts.py` the app's, `stand-in-fonts.py` the ones for comparing |

## Port a page

The steps, in the order that keeps the app running:

1. Read the React page in `src/routes/<page>.tsx` and list its components. Compare them with
   [the shared parts](#shared-parts): some exist here, others are still to be written.
2. Look for the logic in `crates/core` before writing any. Types, sorting, filters, number formats and
   every word on the page (`oi_core::copy`) are ported already.
3. Write the page's entity in `src/pages/<page>.rs`, with a `new(app, window, cx)` that the shell calls.
   Start with the skeleton of the page.
4. Add its states to the pictures, compare, and write the headless tests.

`Page` in `components/app_shell/page.rs` has a variant for each route. The shell makes a new page when the
route or the account in view changes, and only then, so a page starts with fresh choices and never has
to reset them. Settings and the Watchlist are the exceptions: they show without an account and stay when
it changes. Storage, Cases, Terminals and the Trade-up finder work on one account; while all accounts are in
view the shell asks which one, and the page is not made.

A route has no parameters. A link that opens Items with a search calls `app.open_items(search, cx)`, and
the Items page reads `app.items_search()` in `new`. Any other way to Items has an empty search.
`app.open_settings(SettingsTab::Accounts, cx)` opens a category of the settings.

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
`HistoryPanel`, `BreakdownPanel`, `TextField`. Something small that no page cares about, like whether a
list is open, can stay in the element: `Select`, `Segmented` and `Tooltip` keep it with
`window.use_keyed_state`, so a page makes a new one in every `render`. Everything else is a function that
takes `cx: &App` and returns an element. The words come from `oi_core::copy`, the colours from `colors(cx)`, the sizes
from `TypeScale`.

## State and fetching

`AppState` has what every page shares: the live snapshot, the settings, the account in view, the route.
There is one, and a page watches it with `cx.observe`. `app.settings()` reads the settings.
`app.change_settings(|settings| settings.currency = currency, cx)` changes them, stores them under the
React app's key, and applies the theme. `reset_settings` brings the first ones back.
`app.item_view()` and `set_item_view` are the choice between list and grid, which Items and Storage share.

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
`app.revision()` also changes when the live connection comes back, because another server counts from the start.
While another path of the same account loads, the old data stays. `Remote::new(..).without_previous()`
shows the skeleton instead, for data the user can act on, like the contracts of the EV finder.

Draw from `remote.read(cx).data(cx)`: `Loading` is the skeleton, `Error` is `load_error` with
`Remote::retry`, `Ready` is the page. The shell makes a new page for another account, so a page never
resets its own choices.

The Watchlist is the same for every account, so it asks without one and by `app.global_revision()`. The
server pushes nothing when an item is added or removed. The page therefore counts its own changes along
with the revision, and the count only grows.

To ask the server to do something, see `state/actions.rs`: `post`, a state for "running" and "failed",
and the outcome arrives with the next snapshot. Keep the `Task` of `cx.spawn` in a field when it should
end with the page, because dropping a task cancels it. `detach` is for work that has to finish.

A view draws again only after `cx.notify()`. A change that does not show up is nearly always a missing `notify` or a missing
`observe`.

`post_json(path, &body, cx)` is `post` with a body of its own. A move, a note and a new name go through it.

`open_link(link, cx)` hands a link to the system. The server's `steam://` links and the highlight reels go
that way: GPUI cannot play a video, so a reel opens in the browser.

## Signing in

The app signs in with a QR code and nothing else, as the React app does. It never sees a password or a
token. `LoginCard` has the steps, for the first account in the shell and for every other one in the dialog
of `open_sign_in(app, target, window, cx)`. It asks the server for a code, and everything after that comes
with the snapshot: the code in `app.login()`, and the account that signed in in `app.last_login()`.

- The dialog takes any `last_login` with another sequence number than the one it found when it opened.
  It then closes and leaves an outcome in `AppState`, which `login_outcome` shows above the page.
- When it closes before that it calls the sign-in off, also while the request for the code is running.
  Otherwise the server would keep the code, and the next dialog would show it.
- The request ends with the card, so its answer cannot reach the next dialog.

`account_actions` has the two buttons for a broken account, "Reconnect" and "Sign in again". Tests and
pictures sign in to the fixture only.

## Tables and long lists

`components/holdings.rs` is for ten rows: it measures every cell to set the column widths, and draws every
row. Anything longer is one of these:

- `ItemCollection` for items. It has the table, the cards, the filter, the sort and the selection. Items and
  Storage use this one.
- `DataTable<R>` for other rows. The Watchlist's columns are in `components/watchlist_table/columns.rs`.

```rust
let items = cx.new(|cx| ItemCollection::new(look, app.item_view(), DEFAULT_ITEM_SORT, cx));
let watches = [
    // What is ticked or shown has changed.
    cx.observe(&items, |this, items, cx| this.offer(items.read(cx).selected(), cx)),
    // A button inside an item was pressed.
    cx.subscribe(&items, |this, _, action: &ItemAction, cx| this.act(action, cx)),
];
```

Tell it what changed, from the page's observers and not from `render`:

| Call | When | Scroll position |
| --- | --- | --- |
| `set_items` | The server's answer changed. Items that say the same keep what was worked out about them | Stays |
| `set_filter` | Search, account, place, category or highlights | Goes to the top |
| `set_look` | Currency, float threshold, names of accounts | Stays |
| `set_view` | List or cards. Both have the same selection | Each has its own |

`selected()` is what is ticked and shown. An item that the filter hides stays ticked and comes back with it,
but no button acts on it meanwhile. The next tick drops the hidden ones. Shift with a click ticks everything
from the last item pressed to this one, which the React app does not have.

A `DataTable` gets its columns, a function for the key of a row, and the height of a row:

```rust
let price = Column::new("price", "Price", Track::share(0.9, 96.0), |row: &Arc<Row>, _, _, cx| money(row, cx))
    .right()
    .sorted_by(|row| row.price.into());
```

- `Track::share(share, minimum)` divides the width as `minmax(minimum, share fr)` does. `.optional(n)` lets a
  column go when there is no room, the lowest number first.
- `Columns::compact` is the layout for when the required columns do not fit either. A sort menu takes the
  place of its first heading.
- Write the closure for `sorted_by` where it is passed. In a variable of its own, Rust does not see that the
  result borrows from the row.
- `selectable(selection, cx)` adds the column of boxes. The `Selection` belongs to whoever reads it.

How it stays fast, and what to keep in mind when changing it:

- The table is a `uniform_list` and draws the rows in view. GPUI asks for the first row twice more in each
  frame, to measure it. The cards are a `gpui::list`, because a row of cards is as high as its tallest one.
- `Order` keeps the sorted rows and sorts again only for other rows or another sort. `Sorter` remembers the
  rank of every row, so a filter does not compare names again.
- A row is a function of the item and never an entity. Hovering one draws the list's frame again, which
  is some twenty rows.
- A cell gets its width, so it can leave out what does not fit without measuring.
- `CARGO_PROFILE_DEV_OPT_LEVEL=3 cargo run -p oi-ui --features fixture --example pictures -- --measure` prints
  how long sorting, filtering and a frame take with 5000 and 20000 items. The made-up accounts do not build
  with `--release`.
- `gpui::list` lends its `ListState` to nobody while it asks for a row. Reading it there panics.

`tests/headless/table.rs` counts the drawn cells. Give a list a parent whose height is limited, or every
row counts as in view.

## Lists that open and dialogs

`Select` is the list for every choice out of several. For something else that opens at a trigger, copy
`components/select/list.rs`. What it does, and why:

- `deferred(...)` draws the list after the page, so nothing covers it and no scroll area cuts it off.
- `anchored()` with `attach` puts it beside the trigger and on the other side when there is no room, and
  `snap_to_window_with_margin` keeps it inside the window. The trigger's place comes from a `canvas` in it.
- `.occlude()` keeps the pointer from what is behind it.
- `.on_mouse_down_out(...)` closes it. The press on the trigger is outside too, so it is left out there, or
  the list would close and open again.
- The focus goes into the list and back to the trigger.

A dialog is a view of its own, opened from any click:

```rust
let options = DialogOptions { backdrop_closes: true, ..DialogOptions::new("Item", px(640.0)) };
open_dialog(options, window, cx, |window, cx| ItemDialog::new(item, window, cx));
```

`DialogLayer` draws it over the whole window and does the rest: the width and the frame, the backdrop, Tab
that goes round inside, Escape, and the focus that comes back. The focus starts on the dialog itself;
a view that wants it in a field calls `field.focus(window, cx)` in its `new`. `close_dialog(window, cx)`
closes the topmost one. `lock_dialog(true, cx)` keeps it open while something is under way that cannot be
stopped. A dialog can open another above it. When the button that opened it is gone by the time it closes,
the focus has nowhere to go back to: `fall_back_to(handle, cx)` names another place for this one time.

`confirm_danger(words, window, cx, on_confirm)` is the one that asks before something that cannot be undone.
`on_confirm` returns a `Task<Result<(), SharedString>>`: it closes on `Ok`, and stays with the message on
`Err`.

A dialog is drawn after the page but is not `deferred`. That way the lists and tooltips in it, which
are, come out above it.

GPUI has no property for `aria-modal`. A screen reader can still walk out of the dialog into the page.

## Text fields

`TextField` is an entity, because it keeps the text, the selection and the undo history:

```rust
let options = FieldOptions {
    placeholder: "Search items".into(),
    kind: FieldKind::Search,
    max_length: Some(100),
    ..FieldOptions::new("Search")
};
let search = cx.new(|cx| TextField::new(options, app.items_search().clone(), window, cx));
let watch = cx.subscribe(&search, |this, _, event, cx| match event {
    TextFieldEvent::Changed(text) => this.filter(text, cx),
    TextFieldEvent::Submitted => {} // Enter
});
```

- `FieldKind`: `Text`, `Search` (a button that empties it, and Escape), `Number` (`field.number(cx)` reads
  it) and `Hidden`. `FieldLook`: `Toolbar`, `Inline(height)` for names and notes, `Bare` without a frame.
- `set_text` is for code and emits nothing. `set_disabled` and `set_error` do what they say; an error stands
  below the field.
- Text from an input method arrives as `Changed` once it is finished, not while it is composed.
- Escape in a field that has nothing to empty goes on to the dialog around it.
- Selected letters keep their colour on a pale fill, where the browser turns them on a solid one.
  `gpui-base` has no colour for them.

Do not build a field from `on_key_down`. That breaks for everyone who writes with an input method.

## Keys and focus

- `src/keys.rs` turns keys into actions, and the element nearest to the focus that has an `on_action` for
  one gets it. So Escape (`Dismiss`) closes an open list, and the next one the dialog around it. An
  element that does not want it after all calls `cx.propagate()`.
- `tab_index(0)` makes something reachable with Tab. `pressable` does it for buttons, together with the
  role, the name and the focus ring. Use one of the buttons in `components/button.rs` for anything that can
  be pressed.
- GPUI does not move the focus by itself. `window_root` acts on Tab and Shift+Tab, and keeps them inside an
  open dialog.
- GPUI sends keys only to the elements around the focus. `window_root` therefore has a focus of its own,
  which it takes when the window opens, on a click beside everything and when the focused element is gone.
  Tab starts at the top from there.
- `focus_ring` shows only for the keyboard, like `:focus-visible`, and has the element come into view. Any
  other clickable `div` has to call it itself.
- Enter and Space press a focused element that has `on_click`, when the key is let go and only if the
  focus is still there.
- A disabled button gets `tab_stop(false)` and no click handler. An element with a focus handle of its own
  (`track_focus`) takes both settings from the handle: `handle.tab_index(0).tab_stop(true)`.

## Shared parts

Written, in `src/components/`:

| Part | For |
| --- | --- |
| `button`: `button`, `small_button`, `primary_button`, `destructive_button`, `destructive_outline_button`, `ghost_button`, `pill`, `pill_frame`, `pressable`, `focus_ring` | Everything that can be pressed, and toggle chips |
| `text_field`: `TextField` | A line of text, a search, a number, a hidden code |
| `select`: `Select`, `SelectOption` | A choice out of a list, with a search field from eight options on. `.icon(...)` makes the trigger a small button |
| `disclosure`: `disclosure` | A line of words with a triangle that opens what is below it |
| `scroll_region`: `rest_of_page`, `scrollable`, `scroll_region`, `scrollable_row`, `keeps_wheel` | The part of a page that scrolls. `scroll_region` can have the focus itself and scrolls by keys |
| `figures`: `Figures` | Whether the numbers of `bar_list` and `donut_chart` are money or a count |
| `segmented`: `Segmented`, `Segment` | A few choices side by side, as words or icons. `SegmentedLook::Tabs` for tabs |
| `radio_group`: `RadioGroup` | The keys and roles of a radio group, for choices that look like something else: `Segmented` and the pickers of the settings |
| `settings_section`: `settings_section`, `settings_rows`, `settings_row`, `select_box` | A titled section of the settings, and a card of rows with a control each |
| `svg_picture`: `SvgPicture` | A drawing in its own colours that is made while the app runs, like the QR code. `icon` is for drawings of one colour that the app ships |
| `checkbox`: `checkbox`, `Checked`, `disabled` | The box alone, also half ticked. Unticked it has the greys of the browser, not of the palette. The words beside it are the caller's |
| `chip`: `Chip`, `chip_row` | Small labels, one that can be pressed, one with a cross |
| `tooltip`: `Tooltip` | The name of a picture, for the pointer and the keyboard |
| `dialog`: `open_dialog`, `close_dialog`, `lock_dialog`, `confirm_danger`, `confirm_danger_for` | Dialogs. The last one belongs to a part of the page and closes when that part goes |
| `notice`: `open_notice` | A message in a window of its own, for when there is no page |
| `empty_state`: `empty_state`, `filtered_empty` | A section with nothing in it, and a list whose filters hide everything |
| `choose_account` | The card that asks for an account. The shell shows it |
| `text`: `text`, `truncated`, `paragraph`; `spaced_text`: `spaced`, `kicker` | Words. Titles and small capitals have letter spacing |
| `page_header`: `page_title`, `page_header` | The top of a page, with its buttons |
| `panel`: `card`, `panel`, `panel_title` | Cards |
| `icon`: `icon`, `busy_icon` | Drawings, and one that turns |
| `skeleton`: `Skeleton`, `loading_region` | Placeholders that pulse together |
| `item_table_skeleton`, `data_table::TableSkeleton` | The table before its rows are there |
| `load_error`: `load_error`, `titled_error`, `band`, `retry_button`, `failure_note` | A page that failed, and any band with a way out. `failure_note` is one sentence next to what failed |
| `item_thumb`, `item_label`, `holdings::item_link` | An item's picture, name, and link |
| `bar_list`, `donut_chart`, `value_chart`, `change_line` | Charts. `donut_chart` takes a `Readout`: the words and the kind of number in its middle |
| `item_collection`: `ItemCollection`, `ItemFilter`, `ItemsLook` | Items as a table or as cards, with filter, sort and selection |
| `data_table`: `DataTable`, `Column`, `Track`, `Compact` | Any other long table |
| `watchlist_search`: `WatchlistSearch`; `watchlist_table`: `WatchlistTable` | The two parts of the Watchlist |
| `item_grid`: `ItemGrid`; `item_grid_card` | The cards alone, for a list without a table |
| `transfer_bar`: `TransferBar`, `Move`, `connect` | Rises for a selection, asks where to, and before it moves. `connect` sends the request and passes the result to `answer`. With one item ticked it has the editor of its note |
| `transfer_status`: `TransferStatus` | The banner of a move that runs or just ended. The shell shows it under every page |
| `pages/item_list`: `look`, `act`, `sync_bar` | What Items and Storage do the same way around an `ItemCollection` |
| `unit_card`, `unit_strip` | Storage units, in a column or a row |
| `organiser_panel`, `organiser_rule_form`, `plan_preview` | The rules that sort the units, and what they would move |
| `item_inspect`: `open_inspect` | The dialog about one item |
| `inline_editor`: `InlineEditor`; `note_editor` | A name or a note that is changed in its own place |
| `suggest_field`: `SuggestField` | A field for any text that lists known ones, like an `input` with a `datalist` |
| `popover`: `below` | Puts a panel under the button that opened it |
| `icon_button`: `IconButton` | A small drawing that can be pressed, without a frame |
| `view_toggle`, `tiers_help`, `export_items` | Controls of the item pages |
| `item_cell`, `item_highlights`, `item_attachments`, `float_bar` | What an item's row and card are made of: name, tier, stickers, charms, note, wear |
| `highlight_disclosure`: `HighlightDisclosure` | The badge that opens the reasons an item stands out |
| `inspect_button` | Opens an item in the viewer. Emits `ItemAction::Inspect` |
| `monthly_bars`: `MonthlyBars` | Columns per month |
| `terminal_activate`: `TerminalActivate`, `confirm_activation` | Activates a sealed Terminal after a question. Items can open the same question |
| `reveal`: `Reveal` | A part of the page that grows in and out |
| `item_search`: `item_search`, `search_field`, `needle` | A search above a list, with a button that ends it |
| `rarity_picker`: `rarity_picker` | The circles of Trade-up that choose a weapon rarity |
| `tradeup_inputs`, `tradeup_summary`, `tradeup_outcomes`, `tradeup_finder_controls`, `tradeup_finder_results` | The parts of the Trade-up page. The odds and the contracts are the server's |
| `scrollbar`: `scrollbar` | The bar beside a long list, which GPUI does not draw |
| `stale_banner`, `partial_notice`, `sync_error`, `account_status`, `connection_problem`, `status_dot` | The state of the server and the accounts. The shell shows them, so a page does not |

The React app has no toasts, so none are missing: what went wrong stands next to the button that caused it.

Some parts differ from React on purpose. The view toggle (List and Grid) is a radio group like the other
segmented controls, so it is one stop for Tab and the arrows choose; React has two buttons there. The
tabs of the breakdown work the same way. A card keeps its three figures on one line like React, and
shortens the charms' value where React lets it run into the next card. GPUI has no property for `aria-sort`, so a heading's name says it: "Price, descending".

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
- GPUI counts the space after the last word of a line, and a browser does not. `paragraph` gives its words
  that much more room, or they would wrap a word too early.
- `main` scrolls, for a window too low for the page. GPUI sees only its direct children, so a page must
  be as high as its content: no `.min_h(px(0.0))` on the way down to a list, which has a least height.
  A page with a scroll area of its own puts it in `rest_of_page`, or the page gets as long as what is in it.
- GPUI lets every scroll area under the pointer scroll at once. `scrollable` and `list_body` keep the wheel
  until their content is at its end. Do not call `overflow_y_scroll` in a page.
- GPUI does not scroll to what Tab reaches. `components/bring_into_view.rs` does: `focus_ring` says where an
  element is, and every `scrollable` around it follows. A panel above the page needs `keeps_page_still`.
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
- `gpui_base::init` asks the system whether it wants less motion, which GPUI itself does not. Everything that
  moves has to look at `cx.reduce_motion()`. The tests and pictures turn it on.
- `.hover(...)` can be set once per element. The second call panics in a debug build, so a button that needs
  another hover colour cannot start from `button`.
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
- `screen.click` fails when the text lies outside the window. `screen.scroll_to` brings it into view.
- `screen.press("tab")` only presses the key. `screen.strike("enter")` also lets it go, which is what presses
  a focused button. `screen.type_text("ak")` types.
- `screen.host` holds what left the app (`posted`, `saved`, `opened`) and decides what comes back: `answers`
  can be `Failure`, `Never` or `Held` until `pass_held` or `fail_held`; `replace` puts other data in place of
  the server's; `posted_to(path)` has the bodies sent to one path; `drop_stream` ends the live connection.
- A post changes the server and not the screen, because the test drives the live connection:
  `screen.show(&screen.host.state())` sends what the server has now.
- `screen.host.answers` decides what a request gets: the server's answer, a failure, nothing, or the answer
  later. `fail_held()` ends the wait. `asked_for(path)` and `posted_to(path)` are the requests so far.
- `screen.restart(cx)` opens the app again on the same data folder.
- `screen.host.script` does the same for one path. A `Rule` gives an answer of the test's own, holds
  requests until `let_go` or `host.let_through`, or lets the server act and loses its answer. `requests_to(path)` lists the
  whole path and the body of what was sent there. Anything that spends something is tested with these.
  `abandoned(path)` counts the held requests that nobody waits for any more, so a test sees that
  something was cancelled.
- `screen.wait(duration)` moves the clock. Nothing waits for real time.
- A row that a `uniform_list` has not drawn does not exist for a test. Scroll first, or open a taller
  window.

A part that no page uses yet is tested in `tests/support/gallery.rs`, a view with every shared part once.
`Gallery::stage(cx)` opens it in the app's own window root, with the same eyes and hands as `Screen`.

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
- `parts/` has the shared parts by themselves, from the gallery of the tests. React has no such page, so
  there is nothing to compare them with. `--only parts` makes only these.
- `own-fonts/` has the Dashboard with the fonts the app ships.

To add a state, add an entry to the list of its page in `examples/pictures/states/`, or to `DASHBOARD` in
`examples/pictures/states.rs`:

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
the window tall enough for the whole page, `arrange` scripts some answers before the page opens, and
`prepare` clicks, hovers and presses keys through `Screen`.

```sh
cargo run -p oi-ui --features fixture --example pictures -- --out pictures --only items-search
```

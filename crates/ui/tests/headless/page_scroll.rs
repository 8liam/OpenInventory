//! The page in a low window: a list does not get lower than a few rows, so the page around it
//! scrolls, and everything can be reached with the wheel and with the keyboard.

use crate::harness::{MAIN, Screen, Start};
use gpui::{Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext, point, px};
use oi_core::copy::{cases, items, storage, terminal, watchlist};
use oi_core::items::listed_inventory::ListedInventory;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::storage::config::storage_api::ITEMS;
use oi_core::storage::types::TransferState;
use oi_ui::state::Route;

const NARROW: (f32, f32) = (390.0, 560.0);
const LOW: (f32, f32) = (1024.0, 600.0);
/// Wide enough for the units beside their contents.
const LOW_AND_SPLIT: (f32, f32) = (1200.0, 420.0);
/// High enough for every row, to see which one is the last.
const ALL_ROWS: f32 = 12_000.0;
/// From the top of a tab to the top of its words.
const TAB_ICON: Pixels = px(33.0);
const LISTS: [(Route, &str); 3] = [
    (Route::Storage, storage::DESCRIPTION),
    (Route::Items, items::DESCRIPTION),
    (Route::Watchlist, watchlist::PAGE_DESCRIPTION),
];
const SETTINGS_DESCRIPTION: &str = "Stored on this computer.";

fn open(route: Route, window: (f32, f32), cx: &mut TestAppContext) -> Screen {
    let start = Start {
        window,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.open_page(route);
    screen
}

/// What a test finds a list by.
struct List {
    first: String,
    last: String,
    footer: String,
}

impl List {
    /// Of the list on screen, in a window with room for all of it.
    fn of(screen: &mut Screen, window: (f32, f32)) -> Self {
        let inventory: ListedInventory = screen.host.fetch(&format!("{ITEMS}?account={MAIN}"));
        let name = |name: &str| name.rsplit(" | ").next().unwrap_or(name).to_owned();
        let names = inventory.items.iter().map(|item| name(&item.name));
        let names: Vec<_> = names.chain(WATCHED.map(str::to_owned)).collect();
        screen.resize((window.0, ALL_ROWS));
        let mut counts = (1..=inventory.items.len()).map(|count| format!("{count} rows"));
        let footer = counts.rfind(|count| screen.find(count).is_some()).unwrap();
        let end = screen.at(&footer).top();
        let mut rows: Vec<_> = names
            .into_iter()
            .filter_map(|name| Some((screen.find(&name)?.top(), name)))
            .filter(|(top, _)| *top < end)
            .collect();
        rows.sort_by_key(|(top, _)| *top);
        screen.resize(window);
        Self {
            first: rows.first().unwrap().1.clone(),
            last: rows.pop().unwrap().1,
            footer,
        }
    }
}

/// The ends of the watchlist, which the inventory may know nothing of.
const WATCHED: [&str; 2] = ["Howl (Factory New)", "Removed From The Game"];

/// Where the page ends: above the banner of a move, the tabs or the edge of the window.
fn page_end(screen: &mut Screen) -> Pixels {
    let window = screen.window_area();
    let tabs = (window.size.width < px(768.0)).then(|| screen.at("Watchlist").top() - TAB_ICON);
    let banner = screen.find(MOVING).map(|words| words.top());
    let ends = [Some(window.bottom()), tabs, banner].into_iter().flatten();
    ends.reduce(Pixels::min).unwrap()
}

const MOVING: &str = "Moving 5 of 12 from Inventory to Play skins";

#[track_caller]
fn in_view(screen: &mut Screen, texts: &[&str]) {
    let end = page_end(screen);
    for text in texts {
        let place = screen.at(text);
        assert!(
            place.top() >= px(0.0) && place.bottom() <= end,
            "{text} is at {place:?}, and the page ends at {end:?}"
        );
    }
}

fn wheel(screen: &mut Screen, position: Point<Pixels>, down: f32) {
    screen.cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.0), px(-down))),
        ..ScrollEvent::default()
    });
    screen.settle();
}

/// Turns the wheel in the middle of the page until nothing moves any more.
fn wheel_to_the_end(screen: &mut Screen) {
    let window = screen.window_area();
    let place = point(window.center().x + px(60.0), page_end(screen) - px(80.0));
    for _ in 0..12 {
        wheel(screen, place, 5000.0);
    }
}

fn wheel_reaches_the_end(route: Route, window: (f32, f32), cx: &mut TestAppContext) {
    let mut screen = open(route, window, cx);
    let list = List::of(&mut screen, window);
    wheel_to_the_end(&mut screen);
    in_view(&mut screen, &[&list.last, &list.footer]);
}

/// Past the controls to the list, whose End is its last row.
fn press_end_in_the_list(screen: &mut Screen, last: &str) {
    for _ in 0..60 {
        screen.press("tab");
        screen.press("end");
        if screen.find(last).is_some() {
            return;
        }
    }
}

fn keys_reach_the_end(route: Route, window: (f32, f32), cx: &mut TestAppContext) {
    let mut screen = open(route, window, cx);
    let list = List::of(&mut screen, window);
    press_end_in_the_list(&mut screen, &list.last);
    in_view(&mut screen, &[&list.last, &list.footer]);
}

#[gpui::test]
fn the_wheel_reaches_the_end_of_the_units_items(cx: &mut TestAppContext) {
    wheel_reaches_the_end(Route::Storage, NARROW, cx);
}

#[gpui::test]
fn the_wheel_reaches_the_end_of_the_items(cx: &mut TestAppContext) {
    wheel_reaches_the_end(Route::Items, NARROW, cx);
}

#[gpui::test]
fn the_wheel_reaches_the_end_of_the_watchlist(cx: &mut TestAppContext) {
    wheel_reaches_the_end(Route::Watchlist, NARROW, cx);
}

#[gpui::test]
fn the_keyboard_reaches_the_end_of_the_units_items(cx: &mut TestAppContext) {
    keys_reach_the_end(Route::Storage, NARROW, cx);
}

#[gpui::test]
fn the_keyboard_reaches_the_end_of_the_items(cx: &mut TestAppContext) {
    keys_reach_the_end(Route::Items, NARROW, cx);
}

#[gpui::test]
fn the_keyboard_reaches_the_end_of_the_watchlist(cx: &mut TestAppContext) {
    keys_reach_the_end(Route::Watchlist, NARROW, cx);
}

#[gpui::test]
fn the_end_shows_beside_the_units_too(cx: &mut TestAppContext) {
    wheel_reaches_the_end(Route::Storage, LOW_AND_SPLIT, cx);
}

#[gpui::test]
fn the_keyboard_reaches_the_last_card(cx: &mut TestAppContext) {
    let mut screen = open(Route::Storage, NARROW, cx);
    let list = List::of(&mut screen, NARROW);
    screen.app(|app, cx| app.set_item_view(ItemViewMode::Grid, cx));
    press_end_in_the_list(&mut screen, &list.last);
    // The first unit's card says it too, but the footer is drawn later.
    in_view(&mut screen, &[&list.last, "13 items"]);
}

#[gpui::test]
fn a_list_scrolls_before_the_page_does(cx: &mut TestAppContext) {
    let mut screen = open(Route::Storage, NARROW, cx);
    let list = List::of(&mut screen, NARROW);
    let (top, row) = (
        screen.at(storage::DESCRIPTION).top(),
        screen.at(&list.first).top(),
    );
    let place = point(px(250.0), page_end(&mut screen) - px(20.0));
    wheel(&mut screen, place, 30.0);
    assert_eq!(screen.at(storage::DESCRIPTION).top(), top, "the page moved");
    assert_eq!(screen.at(&list.first).top(), row - px(30.0));
    // At the end of the list the same wheel moves the page.
    wheel_to_the_end(&mut screen);
    let end = screen.at(storage::DESCRIPTION).top();
    assert!(end < top, "the page did not move");
    // Back up it is the list again that goes first.
    let (last, footer) = (screen.at(&list.last).top(), screen.at(&list.footer).top());
    wheel(&mut screen, point(px(250.0), footer - px(60.0)), -30.0);
    assert_eq!(screen.at(storage::DESCRIPTION).top(), end);
    assert_eq!(screen.at(&list.last).top(), last + px(30.0));
}

#[gpui::test]
fn the_wheel_over_the_row_of_units_moves_the_page(cx: &mut TestAppContext) {
    let mut screen = open(Route::Storage, NARROW, cx);
    let unit = screen.at("13 items");
    wheel(&mut screen, unit.center(), 40.0);
    let moved = screen.at("13 items");
    assert_eq!(moved.left(), unit.left());
    assert_eq!(moved.top(), unit.top() - px(40.0));
}

#[gpui::test]
fn tab_brings_what_it_reaches_into_view(cx: &mut TestAppContext) {
    let mut screen = open(Route::Storage, NARROW, cx);
    wheel_to_the_end(&mut screen);
    let header = screen.at("OpenInventory").bottom();
    assert!(screen.at("Organise\u{2026}").top() < header);
    // Backwards from the end of the window, over the list to the buttons of the page.
    for _ in 0..80 {
        screen.press("shift-tab");
        if screen.at("Organise\u{2026}").top() >= header {
            return;
        }
    }
    panic!("the buttons never came back");
}

#[gpui::test]
fn tab_scrolls_a_part_of_the_page_too(cx: &mut TestAppContext) {
    let mut screen = open(Route::Storage, NARROW, cx);
    screen.click("Organise\u{2026}");
    let end = page_end(&mut screen);
    assert!(
        screen.at("Add rule").top() > end,
        "it is in view to begin with"
    );
    let title = screen.at(storage::DESCRIPTION).top();
    for _ in 0..40 {
        screen.press("tab");
        if screen.at("Add rule").bottom() <= end {
            break;
        }
    }
    in_view(&mut screen, &["Add rule"]);
    assert_eq!(screen.at(storage::DESCRIPTION).top(), title);
}

#[gpui::test]
fn keys_in_a_field_leave_the_page_where_it_is(cx: &mut TestAppContext) {
    let mut screen = open(Route::Items, NARROW, cx);
    screen.click("Search items");
    screen.type_text("e");
    let top = screen.at(items::DESCRIPTION).top();
    screen.press("end");
    screen.press("down");
    assert_eq!(screen.at(items::DESCRIPTION).top(), top);
}

#[gpui::test]
fn a_page_opens_at_its_top_again(cx: &mut TestAppContext) {
    for (route, description) in LISTS {
        let mut screen = open(route, NARROW, cx);
        let top = screen.at(description).top();
        wheel_to_the_end(&mut screen);
        assert!(screen.at(description).top() < top);
        // The Dashboard fits, so the page is at its top there and stays so.
        screen.open_page(Route::Dashboard);
        screen.open_page(route);
        assert_eq!(screen.at(description).top(), top);
    }
}

#[gpui::test]
fn pages_that_scroll_a_part_of_themselves_keep_their_header(cx: &mut TestAppContext) {
    let pages = [
        (Route::Dashboard, "Refresh", "Insights"),
        (Route::Cases, cases::DESCRIPTION, cases::RARITY_TITLE),
        (Route::Settings, SETTINGS_DESCRIPTION, "Theme"),
    ];
    for (route, header, inside) in pages {
        let mut screen = open(route, NARROW, cx);
        let (top, before) = (screen.at(header).top(), screen.at(inside).top());
        wheel_to_the_end(&mut screen);
        assert_eq!(screen.at(header).top(), top, "{route:?}");
        assert!(screen.at(inside).top() < before, "{route:?} stood still");
    }
    let mut screen = open(Route::Terminals, NARROW, cx);
    let top = screen.at(terminal::PAGE_DESCRIPTION).top();
    wheel_to_the_end(&mut screen);
    assert_eq!(screen.at(terminal::PAGE_DESCRIPTION).top(), top);
}

/// Everything at once that takes room from the list.
fn crowded(window: (f32, f32), cx: &mut TestAppContext) -> (Screen, List) {
    let mut screen = open(Route::Storage, window, cx);
    let list = List::of(&mut screen, window);
    let mut state = screen.host.state();
    let snapshot = &mut state.accounts[0].snapshot;
    snapshot.revision += 100;
    snapshot.sync_error = Some("CS2 is running on another device.".to_owned());
    snapshot.transfer = TransferState::Running {
        total: 12,
        done: 5,
        from_name: "Inventory".to_owned(),
        to_name: "Play skins".to_owned(),
        plan: None,
    };
    screen.show(&state);
    screen.shows(&["Parity Main: CS2 is running on another device."]);
    screen.click(&list.first);
    screen.shows(&["1 selected", MOVING]);
    (screen, list)
}

#[gpui::test]
fn a_low_window_with_every_banner_still_shows_the_whole_list(cx: &mut TestAppContext) {
    let (mut screen, list) = crowded(LOW, cx);
    wheel_to_the_end(&mut screen);
    in_view(&mut screen, &[&list.last, &list.footer]);
    // And all the way back.
    let place = screen.window_area().center();
    for _ in 0..12 {
        wheel(&mut screen, place, -5000.0);
    }
    in_view(&mut screen, &["Organise\u{2026}", "1 selected"]);
}

#[gpui::test]
fn the_keyboard_reaches_the_last_row_between_the_banners(cx: &mut TestAppContext) {
    let (mut screen, list) = crowded(LOW, cx);
    screen.press("end");
    in_view(&mut screen, &[&list.last, &list.footer]);
}

#[gpui::test]
fn the_list_fills_a_page_with_room(cx: &mut TestAppContext) {
    for (route, description) in LISTS {
        let window = (1440.0, 900.0);
        let mut screen = open(route, window, cx);
        let list = List::of(&mut screen, window);
        let top = screen.at(description).top();
        let footer = f32::from(screen.at(&list.footer).bottom());
        // The footer has 7px below its words, and the page 24px.
        assert!((footer - (900.0 - 24.0 - 7.0)).abs() <= 3.0, "{footer}");
        wheel_to_the_end(&mut screen);
        assert_eq!(screen.at(description).top(), top, "{route:?} scrolls");
    }
}

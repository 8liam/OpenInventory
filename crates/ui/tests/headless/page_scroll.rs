//! The page in a low window: a list does not get lower than a few rows, so the page around it
//! scrolls, and everything can be reached with the wheel and with the keyboard.

use crate::harness::{MAIN, Screen, Start};
use gpui::{Pixels, Point, ScrollDelta, ScrollEvent, TestAppContext, point, px};
use oi_core::copy::{cases, items, storage, terminal, tradeup, watchlist};
use oi_core::items::listed_inventory::ListedInventory;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::storage::config::storage_api::ITEMS;
use oi_core::storage::types::{StorageUnit, TransferState};
use oi_ui::state::Route;
use std::time::Duration;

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
/// One of the themes to choose from in the settings.
const PALETTE: &str = "Nord";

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
    /// The first row whose name no other item has. Of several, a test finds the one drawn last.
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
            .iter()
            .filter_map(|name| Some((screen.find(name)?.top(), name)))
            .filter(|(top, _)| *top < end)
            .collect();
        rows.sort_by_key(|(top, _)| *top);
        screen.resize(window);
        let is_only = |name: &String| names.iter().filter(|other| *other == name).count() == 1;
        let mut only = rows.iter().filter(|(_, name)| is_only(name));
        Self {
            first: only.next().unwrap().1.clone(),
            last: rows.last().unwrap().1.clone(),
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

/// The last row whole above the footer, and the footer above the end of the page.
fn shows_the_end(screen: &mut Screen, list: &List) -> bool {
    let end = page_end(screen);
    let (Some(last), Some(footer)) = (screen.find(&list.last), screen.find(&list.footer)) else {
        return false;
    };
    last.top() >= px(0.0) && last.bottom() <= footer.top() && footer.bottom() <= end
}

#[track_caller]
fn end_in_view(screen: &mut Screen, list: &List) {
    let places = (screen.find(&list.last), screen.find(&list.footer));
    let end = page_end(screen);
    assert!(
        shows_the_end(screen, list),
        "{} and {} are at {places:?}, and the page ends at {end:?}",
        list.last,
        list.footer
    );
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
    end_in_view(&mut screen, &list);
}

/// Past the controls to the list, whose End is its last row.
fn keys_reach_the_end(route: Route, view: ItemViewMode, cx: &mut TestAppContext) {
    let mut screen = open(route, NARROW, cx);
    let mut list = List::of(&mut screen, NARROW);
    if view == ItemViewMode::Grid {
        list.footer = list.footer.replace("rows", "items");
    }
    for _ in 0..60 {
        // End on the switch between the two views chooses the cards.
        screen.app(|app, cx| app.set_item_view(view, cx));
        screen.press("tab");
        screen.press("end");
        if shows_the_end(&mut screen, &list) {
            return;
        }
    }
    end_in_view(&mut screen, &list);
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
    keys_reach_the_end(Route::Storage, ItemViewMode::List, cx);
}

#[gpui::test]
fn the_keyboard_reaches_the_end_of_the_items(cx: &mut TestAppContext) {
    keys_reach_the_end(Route::Items, ItemViewMode::List, cx);
}

#[gpui::test]
fn the_keyboard_reaches_the_end_of_the_watchlist(cx: &mut TestAppContext) {
    keys_reach_the_end(Route::Watchlist, ItemViewMode::List, cx);
}

#[gpui::test]
fn the_end_shows_beside_the_units_too(cx: &mut TestAppContext) {
    wheel_reaches_the_end(Route::Storage, LOW_AND_SPLIT, cx);
}

#[gpui::test]
fn the_keyboard_reaches_the_last_card(cx: &mut TestAppContext) {
    // The first unit's card says how many there are too, but the footer is drawn later.
    keys_reach_the_end(Route::Storage, ItemViewMode::Grid, cx);
}

#[gpui::test]
fn the_keyboard_reaches_a_last_card_that_was_never_drawn(cx: &mut TestAppContext) {
    keys_reach_the_end(Route::Items, ItemViewMode::Grid, cx);
}

/// One End in a list of which the last lines are below the end of the page.
fn end_brings_the_footer(view: ItemViewMode, cx: &mut TestAppContext) {
    let mut screen = open(Route::Items, NARROW, cx);
    let mut list = List::of(&mut screen, NARROW);
    if view == ItemViewMode::Grid {
        list.footer = list.footer.replace("rows", "items");
    }
    screen.app(|app, cx| app.set_item_view(view, cx));
    let hidden = page_end(&mut screen) + px(30.0);
    let down = screen.at(&list.footer).top() - hidden;
    let description = screen.at(items::DESCRIPTION).center();
    wheel(&mut screen, description, down.into());
    // By its place: other rows may say the same words.
    let (header, across, below) = match view {
        ItemViewMode::List => ("Select all rows", px(200.0), px(70.0)),
        // Between two cards there is nothing to press.
        ItemViewMode::Grid => ("Select all", px(100.0), px(100.0)),
    };
    let first = point(across, screen.at(header).center().y + below);
    let (end, footer) = (page_end(&mut screen), screen.at(&list.footer));
    assert!(
        first.y < end && footer.top() > end,
        "{first:?} is not above {end:?}, or the footer is, at {footer:?}, after {down:?}"
    );
    // The press ticks it too, and the bar for a move pushes the list down. Space unticks it.
    screen.click_at(first);
    screen.shows(&["1 selected"]);
    screen.press("space");
    screen.wait(Duration::from_secs(1));
    screen.hides(&["1 selected"]);
    let footer = screen.at(&list.footer).top();
    assert!(footer > page_end(&mut screen), "the footer is in view");
    // Not `press`, which draws the window once more by itself.
    screen.cx.simulate_keystrokes("end");
    end_in_view(&mut screen, &list);
}

#[gpui::test]
fn end_brings_the_footer_of_the_rows(cx: &mut TestAppContext) {
    end_brings_the_footer(ItemViewMode::List, cx);
}

#[gpui::test]
fn end_brings_the_footer_of_cards_that_were_never_drawn(cx: &mut TestAppContext) {
    end_brings_the_footer(ItemViewMode::Grid, cx);
}

/// The units scroll beside their contents, and the page around both.
#[gpui::test]
fn a_unit_the_column_brings_into_view_leaves_the_page_still(cx: &mut TestAppContext) {
    const UNIT: &str = "Extra 05";
    let mut screen = open(Route::Storage, LOW_AND_SPLIT, cx);
    let mut state = screen.host.state();
    let snapshot = &mut state.accounts[0].snapshot;
    snapshot.revision += 100;
    let unit = snapshot.units[0].clone();
    snapshot.units.extend((0..12).map(|number| StorageUnit {
        id: format!("extra-{number}"),
        name: format!("Extra {number:02}"),
        ..unit.clone()
    }));
    screen.show(&state);
    let page = screen.at(storage::DESCRIPTION);
    let end = page_end(&mut screen);
    let column = point(page.left() + px(60.0), px(300.0));
    // The wheel takes both back to their top before every Tab, so one Tab alone brings the unit.
    for _ in 0..60 {
        for _ in 0..3 {
            wheel(&mut screen, column, -5000.0);
        }
        assert_eq!(screen.at(storage::DESCRIPTION), page);
        assert!(screen.at(UNIT).top() > end, "it is in view without a Tab");
        // Not `press` here either: the page has to draw what it scrolled to.
        screen.cx.simulate_keystrokes("tab");
        if screen.at(UNIT).bottom() <= end {
            break;
        }
    }
    in_view(&mut screen, &[UNIT]);
    assert_eq!(screen.at(storage::DESCRIPTION), page, "the page moved");
}

#[gpui::test]
fn a_list_scrolls_before_the_page_does(cx: &mut TestAppContext) {
    let mut screen = open(Route::Storage, NARROW, cx);
    let list = List::of(&mut screen, NARROW);
    let place = point(px(250.0), page_end(&mut screen) - px(20.0));
    // The list starts below the window, so at first there is only the page under the pointer.
    let start = screen.at(storage::DESCRIPTION).top();
    wheel(&mut screen, place, 180.0);
    assert_eq!(
        screen.at(storage::DESCRIPTION).top(),
        start - px(180.0),
        "the page stood still"
    );
    let (top, row) = (
        screen.at(storage::DESCRIPTION).top(),
        screen.at(&list.first).top(),
    );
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
        (Route::TradeUp, tradeup::DESCRIPTION, "Pick cheapest"),
        (Route::Settings, SETTINGS_DESCRIPTION, PALETTE),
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
    // The banners leave the first row below the end of the page.
    screen.scroll_to(&list.first);
    in_view(&mut screen, &[&list.first]);
    screen.click(&list.first);
    screen.shows(&["1 selected", MOVING]);
    (screen, list)
}

#[gpui::test]
fn a_low_window_with_every_banner_still_shows_the_whole_list(cx: &mut TestAppContext) {
    let (mut screen, list) = crowded(LOW, cx);
    wheel_to_the_end(&mut screen);
    // That moved the list's footer under the pointer. The rows scroll with the pointer over them.
    let footer = screen.at(&list.footer);
    wheel(
        &mut screen,
        footer.center() - point(px(0.0), px(60.0)),
        5000.0,
    );
    assert_eq!(screen.at(&list.footer), footer, "the page went on");
    end_in_view(&mut screen, &list);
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
    end_in_view(&mut screen, &list);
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

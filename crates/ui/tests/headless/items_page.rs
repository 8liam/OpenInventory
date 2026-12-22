//! The Items page: what it lists, the filters, notes, export and the item's dialog.

use crate::harness::{Answers, MAIN, NARROW, Screen, Start};
use gpui::TestAppContext;
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::items::listed_inventory::ListedInventory;
use oi_core::settings::config::SETTINGS_STORAGE_KEY;
use oi_core::storage::config::storage_api::{ITEM_NOTE, ITEMS};
use oi_ui::platform::Host;
use oi_ui::state::Route;
use serde_json::{Value, json};
use std::time::Duration;

const ACTIVATE: &str = "/api/terminals/activate";
const ACTIVATION: &str = "Activate Sealed Genesis Terminal on Parity Main?";

/// The one in the inventory, with the name its owner gave it.
const REDLINE: &str = "Redline (Field-Tested) \u{201c}Line in the sand \u{1f7e5}\u{201d}";

fn open(start: &Start<'_>, cx: &mut TestAppContext) -> Screen {
    let mut screen = Screen::open(start, cx);
    screen.open_page(Route::Items);
    screen
}

fn search(query: &'static str, cx: &mut TestAppContext) -> Screen {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.app(|app, cx| app.open_items(query.into(), cx));
    screen
}

#[gpui::test]
fn everything_is_listed_with_the_most_valuable_first(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    let path = format!("{ITEMS}?account={MAIN}");
    let inventory: ListedInventory = screen.host.fetch(&path);
    screen.shows(&[
        "Items",
        "Everything you own across inventory and storage units.",
        "Titan (Holo) | Katowice 2014",
        "$149,037.47",
        &format!("{} rows", inventory.items.len()),
    ]);
}

#[gpui::test]
fn the_filters_narrow_the_list_together_and_are_cleared_together(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("Search items");
    screen.type_text("redline");
    screen.shows(&["3 rows", REDLINE, "Redline (Minimal Wear)"]);
    screen.click("All locations");
    screen.click("Play skins");
    screen.shows(&["2 rows"]);
    screen.hides(&[REDLINE]);
    screen.click("All types");
    screen.click("Heavy");
    screen.shows(&["No items match these filters", "Clear filters"]);
    screen.click("Clear filters");
    screen.shows(&["All locations", "All types", "Titan (Holo) | Katowice 2014"]);
    screen.hides(&["3 rows"]);
}

#[gpui::test]
fn only_highlights_say_so_when_there_are_none(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("Highlights only");
    screen.shows(&["7 rows", "Case Hardened (Field-Tested)"]);
    screen.hides(&["Titan (Holo) | Katowice 2014"]);
    screen.click("Search items");
    screen.type_text("no such item");
    screen.shows(&["No highlights match these filters"]);
}

#[gpui::test]
fn a_link_brings_its_search_and_a_second_one_replaces_it(cx: &mut TestAppContext) {
    let mut screen = search("Dragon Lore", cx);
    screen.shows(&["1 row", "Dragon Lore (Factory New)"]);
    screen.app(|app, cx| app.open_items("Howl".into(), cx));
    screen.shows(&["Howl (Factory New)"]);
    screen.hides(&["Dragon Lore (Factory New)"]);
    // News of the server leaves what was typed since alone.
    screen.click("Search items");
    screen.press("end backspace backspace backspace backspace");
    screen.type_text("Leet");
    let state = screen.host.state();
    screen.show(&state);
    screen.shows(&["Leet Museo (Factory New)"]);
}

#[gpui::test]
fn the_view_is_kept_for_storage_and_the_next_visit(cx: &mut TestAppContext) {
    let mut screen = search("redline", cx);
    screen.click("Grid");
    screen.shows(&["3 items", "Select all"]);
    screen.open_page(Route::Storage);
    screen.shows(&["Select all"]);
    screen.open_page(Route::Items);
    screen.shows(&["Select all"]);
}

#[gpui::test]
fn the_files_have_what_the_filters_show(cx: &mut TestAppContext) {
    let mut screen = search("Elite Build", cx);
    screen.click("Export CSV");
    screen.click("Export JSON");
    let saved = screen.host.saved.borrow();
    let names: Vec<_> = saved.iter().map(|file| file.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "openinventory-items-2026-11-18.csv",
            "openinventory-items-2026-11-18.json"
        ]
    );
    // A heading and six rifles.
    assert_eq!(saved[0].content.trim_end().lines().count(), 7);
    assert!(saved[0].content.contains("Elite Build (Factory New)"));
    assert!(!saved[0].content.contains("Redline"));
    assert!(saved[1].content.contains("41000000224"));
    drop(saved);
    screen.click("Search items");
    screen.type_text(" and nothing else");
    screen.click("Export CSV");
    assert_eq!(screen.host.saved.borrow().len(), 2);
}

#[gpui::test]
fn the_card_of_an_item_opens_the_game(cx: &mut TestAppContext) {
    let mut screen = search("Dragon Lore", cx);
    screen.click("Inspect: Souvenir AWP | Dragon Lore (Factory New)");
    screen.shows(&[
        "Paint seed 7 \u{b7} Paint index 344",
        "Skin range 0.0000 to 0.7000",
        "Collections",
        "Inspect in game",
    ]);
    screen.click("Inspect in game");
    let opened = screen.host.opened.borrow().clone();
    let prefix = "steam://run/730//+csgo_econ_action_preview%20";
    let [link] = &opened[..] else {
        panic!("opened {opened:?}");
    };
    let code = link.strip_prefix(prefix).unwrap();
    assert!(!code.is_empty() && code.chars().all(|letter| letter.is_ascii_hexdigit()));
    screen.press("escape");
    screen.hides(&["Inspect in game"]);
    // The button that opened it has the focus again.
    screen.strike("enter");
    screen.shows(&["Inspect in game"]);
}

#[gpui::test]
fn a_reel_opens_in_the_browser(cx: &mut TestAppContext) {
    let mut screen = search("100 Utility Damage", cx);
    let inventory: Value = screen.host.fetch(&format!("{ITEMS}?account={MAIN}"));
    let mut items = inventory["items"].as_array().unwrap().iter();
    let item = items.find(|item| item["id"] == "41000000546").unwrap();
    screen.click("Play highlight");
    assert_eq!(
        *screen.host.opened.borrow(),
        [item["videoUrl"].as_str().unwrap()]
    );
}

/// Its button in a row does what the one on Terminals does.
#[gpui::test]
fn a_sealed_terminal_is_activated_after_a_question(cx: &mut TestAppContext) {
    let mut screen = search("Sealed Genesis Terminal", cx);
    screen.click("Activate\u{2026}");
    screen.shows(&[ACTIVATION]);
    screen.click("Activate permanently");
    assert!(screen.host.posted_to(ACTIVATE).is_empty());
    screen.click("I understand this can't be undone");
    screen.click("Activate permanently");
    let body = r#"{"accountId":"76561198000000001","id":"41000000007"}"#;
    assert_eq!(screen.host.posted_to(ACTIVATE), [body]);
    screen.hides(&[ACTIVATION]);
}

#[gpui::test]
fn the_question_goes_when_the_terminal_does(cx: &mut TestAppContext) {
    let mut screen = search("Sealed Genesis Terminal", cx);
    screen.click("Activate\u{2026}");
    let mut inventory: Value = screen.host.fetch(&format!("{ITEMS}?account={MAIN}"));
    // The same list again changes nothing.
    screen.host.replace(ITEMS, inventory.to_string());
    news(&mut screen, 1);
    screen.shows(&[ACTIVATION]);
    let items = inventory["items"].as_array_mut().unwrap();
    items.retain(|item| item["id"] != "41000000007");
    screen.host.replace(ITEMS, inventory.to_string());
    news(&mut screen, 2);
    screen.hides(&[ACTIVATION]);
    assert!(screen.host.posted_to(ACTIVATE).is_empty());
}

/// The `number`th news of the server, and long enough for the list to be read again.
fn news(screen: &mut Screen, number: u64) {
    let mut state = screen.host.state();
    state.accounts[0].snapshot.revision += number * 100;
    screen.show(&state);
    screen.wait(Duration::from_secs(10));
}

#[gpui::test]
fn a_note_is_written_changed_and_removed(cx: &mut TestAppContext) {
    let mut screen = search("Leet Museo", cx);
    screen.click("Leet Museo (Factory New)");
    screen.click("Add note");
    screen.type_text("Bought for the red playside");
    // News of the server leaves the draft alone.
    let state = screen.host.state();
    screen.show(&state);
    screen.host.answers.set(Answers::Failure);
    screen.press("enter");
    screen.shows(&["The price list is unreadable"]);
    screen.host.answers.set(Answers::FromServer);
    screen.press("enter");
    let bodies = screen.host.posted_to(ITEM_NOTE);
    let body: Value = serde_json::from_str(&bodies[1]).unwrap();
    let note = json!({
        "accountId": MAIN,
        "id": "41000000217",
        "note": "Bought for the red playside",
    });
    assert_eq!(body, note);
    screen.hides(&["The price list is unreadable"]);
}

#[gpui::test]
fn a_draft_belongs_to_the_item_it_was_written_for(cx: &mut TestAppContext) {
    let mut screen = search("Elite Build", cx);
    screen.click("Elite Build (Factory New)");
    screen.click("Add note");
    screen.type_text("Keep");
    screen.click("Elite Build (Factory New)");
    screen.click("Elite Build (Well-Worn)");
    screen.click("Add note");
    screen.press("enter");
    // An empty note on an item without one is nothing to save.
    assert!(screen.host.posted_to(ITEM_NOTE).is_empty());
}

#[gpui::test]
fn with_all_accounts_the_owner_can_be_picked(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = open(&start, cx);
    let theirs: ListedInventory = screen
        .host
        .fetch(&format!("{ITEMS}?account={}", crate::harness::TRADE));
    screen.click("Any account");
    screen.click("A very long Steam persona name");
    screen.shows(&[&format!("{} rows", theirs.items.len())]);
    // The places of the others are gone from the list.
    screen.click("All locations");
    screen.shows(&["Trade stock"]);
    screen.hides(&["Cases & capsules"]);
}

#[gpui::test]
fn another_account_starts_the_location_over(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = open(&start, cx);
    screen.click("All locations");
    screen.click("Play skins");
    screen.shows(&["13 rows"]);
    screen.click("Any account");
    screen.click("A very long Steam persona name");
    screen.shows(&["All locations"]);
    // Nor does it come back with the account it was chosen for.
    screen.click("Filter by account");
    screen.click("Any account");
    screen.shows(&["All locations"]);
    screen.hides(&["13 rows"]);
}

#[gpui::test]
fn the_cards_start_in_the_order_of_the_settings(cx: &mut TestAppContext) {
    let start = Start {
        settings: r#"{"currency":"USD","defaultSort":"name-asc"}"#,
        ..Start::default()
    };
    let mut screen = open(&start, cx);
    let stored = screen.host.read_stored(SETTINGS_STORAGE_KEY);
    assert!(stored.is_some_and(|stored| stored.contains("name-asc")));
    screen.click("Grid");
    screen.shows(&["A\u{2013}Z"]);
    // The table has its own order, whatever the setting says.
    screen.click("List");
    screen.hides(&["A\u{2013}Z"]);
}

#[gpui::test]
fn a_page_without_items_says_so(cx: &mut TestAppContext) {
    let start = Start {
        scenario: "empty",
        account: "76561198000000003",
        ..Start::default()
    };
    let mut screen = open(&start, cx);
    let inventory: Value = screen
        .host
        .fetch(&format!("{ITEMS}?account=76561198000000003"));
    if inventory["items"].as_array().unwrap().is_empty() {
        screen.shows(&["No items in this account yet."]);
    } else {
        screen.hides(&["No items in this account yet."]);
    }
}

#[gpui::test]
fn a_failed_load_is_tried_again(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.host.answers.set(Answers::Failure);
    screen.open_page(Route::Items);
    screen.shows(&["Couldn't load this page", "The price list is unreadable"]);
    screen.hides(&["Export CSV"]);
    screen.host.answers.set(Answers::FromServer);
    screen.click("Try again");
    screen.shows(&["Export CSV", "Titan (Holo) | Katowice 2014"]);
}

#[gpui::test]
fn a_narrow_window_has_all_the_controls(cx: &mut TestAppContext) {
    let start = Start {
        window: NARROW,
        ..Start::default()
    };
    let mut screen = open(&start, cx);
    let (location, kind) = (screen.at("All locations"), screen.at("All types"));
    assert_eq!(location.top(), kind.top(), "the pickers share a line");
    assert!(screen.at("Search items").bottom() < location.top());
    screen.shows(&["Export CSV", "Export JSON", "Highlights only", "Grid"]);
}

//! The Items page over the real server: what the filters leave is what the files hold, the view
//! and the notes are on the disk, and a link leaves the app with the address the server gave.

use super::{MAIN, Running, World};
use gpui::TestAppContext;
use oi_core::items::view_mode::{ItemViewMode, VIEW_MODE_STORAGE_KEY};
use oi_core::storage::config::storage_api::{ITEM_NOTE, ITEMS};
use serde_json::Value;

const SEARCH: &str = "Search items";
const LEET: &str = "Leet Museo (Factory New)";
const LEET_ID: &str = "41000000217";
const DRAGON_LORE: &str = "Souvenir AWP | Dragon Lore (Factory New)";
/// The item with a reel of its own.
const WITH_REEL: &str = "41000000546";
const NOTES: &str = "SELECT note FROM item_notes WHERE item_id = '41000000217'";
const SELECT_ALL: &str = "cmd-a ctrl-a";

fn open(cx: &mut TestAppContext) -> Running {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    app.open_items();
    app
}

fn search(app: &mut Running, words: &str) {
    app.click(SEARCH);
    app.type_text(words);
}

/// The items of the account as the server lists them, beside the page.
fn listed(app: &Running) -> Vec<Value> {
    let path = format!("{ITEMS}?account={MAIN}&currency=USD&marketplace=buff163");
    let inventory = app.host.fetch(&path);
    inventory["items"].as_array().unwrap().clone()
}

fn one(items: &[Value], wanted: impl Fn(&Value) -> bool) -> Value {
    let mut found = items.iter().filter(|item| wanted(item));
    let item = found.next().unwrap().clone();
    assert!(found.next().is_none(), "more than one such item");
    item
}

fn text<'a>(item: &'a Value, field: &str) -> &'a str {
    item[field].as_str().unwrap_or_default()
}

/// The file saved last, as JSON.
fn last_json(app: &Running) -> Vec<Value> {
    let saved = app.host.saved.borrow();
    serde_json::from_str(&saved.last().unwrap().content).unwrap()
}

fn ids(items: &[Value]) -> Vec<String> {
    let ids = items.iter().map(|item| text(item, "id").to_owned());
    ids.collect()
}

fn prices(items: &[Value]) -> Vec<f64> {
    let prices = items.iter().map(|item| item["price"].as_f64().unwrap());
    prices.collect()
}

#[gpui::test]
fn the_files_hold_the_rows_the_search_the_place_and_the_order_leave(cx: &mut TestAppContext) {
    let mut app = open(cx);
    let all = listed(&app);
    app.shows(&[
        &format!("{} rows", all.len()),
        "Titan (Holo) | Katowice 2014",
    ]);
    search(&mut app, "redline");
    app.shows(&["3 rows"]);
    app.click("All locations");
    app.click("Play skins");
    app.shows(&["2 rows"]);
    let mut expected: Vec<String> = all
        .iter()
        .filter(|item| text(item, "name").contains("Redline"))
        .filter(|item| text(item, "locationName") == "Play skins")
        .map(|item| text(item, "id").to_owned())
        .collect();
    expected.sort();
    assert_eq!(expected.len(), 2);

    // The most valuable first, as the list starts.
    app.click("Export JSON");
    let first = last_json(&app);
    let dearest_first = prices(&first);
    assert!(dearest_first[0] > dearest_first[1], "{dearest_first:?}");
    let mut held = ids(&first);
    held.sort();
    assert_eq!(held, expected);

    app.click("Price");
    app.click("Export JSON");
    app.click("Export CSV");
    let second = last_json_before_csv(&app);
    let mut turned = ids(&first);
    turned.reverse();
    assert_eq!(ids(&second), turned);

    let saved = app.host.saved.borrow();
    let names: Vec<_> = saved.iter().map(|file| file.name.as_str()).collect();
    let json = "openinventory-items-2026-11-18.json";
    assert_eq!(names, [json, json, "openinventory-items-2026-11-18.csv"]);
    let lines: Vec<_> = saved[2].content.trim_end().lines().collect();
    assert_eq!(lines.len(), 3, "a heading and two rows");
    assert!(lines[0].contains("\"Asset ID\",\"Item\""), "{}", lines[0]);
    for (line, id) in lines[1..].iter().zip(&turned) {
        assert!(line.starts_with(&format!("\"{id}\",")), "{line}");
        assert!(line.contains("Redline") && line.contains("\"Play skins\""));
    }
}

/// The JSON file saved before the CSV file that came last.
fn last_json_before_csv(app: &Running) -> Vec<Value> {
    let saved = app.host.saved.borrow();
    let json = &saved[saved.len() - 2];
    serde_json::from_str(&json.content).unwrap()
}

#[gpui::test]
fn the_cards_are_chosen_once_for_both_pages_and_for_the_next_start(cx: &mut TestAppContext) {
    let mut app = open(cx);
    app.hides(&["Select all"]);
    app.click("Grid");
    app.shows(&["Select all"]);
    let grid = ItemViewMode::Grid.as_str();
    assert_eq!(app.world.choices()[VIEW_MODE_STORAGE_KEY], grid);
    app.click("Storage");
    app.shows(&["Select all"]);

    let mut app = app.restart(cx);
    app.open_items();
    app.shows(&["Select all"]);
    assert_eq!(app.world.choices()[VIEW_MODE_STORAGE_KEY], grid);
}

#[gpui::test]
fn the_card_of_an_item_sends_that_item_to_the_game(cx: &mut TestAppContext) {
    let mut app = open(cx);
    let item = one(&listed(&app), |item| text(item, "name") == DRAGON_LORE);
    search(&mut app, "Dragon Lore");
    app.shows(&["1 row"]);
    app.click(&format!("Inspect: {DRAGON_LORE}"));
    app.shows(&["Paint seed 7 \u{b7} Paint index 344", "Inspect in game"]);
    assert_eq!(*app.host.links.borrow(), [""; 0]);
    app.click("Inspect in game");
    let link = text(&item, "inspectLink");
    assert!(link.starts_with("steam://run/730//+csgo_econ_action_preview%20"));
    assert_eq!(*app.host.links.borrow(), [link]);
}

#[gpui::test]
fn a_reel_goes_to_the_browser_with_the_address_the_server_gave(cx: &mut TestAppContext) {
    let mut app = open(cx);
    let item = one(&listed(&app), |item| text(item, "id") == WITH_REEL);
    search(&mut app, "100 Utility Damage");
    app.click("Play highlight");
    let reel = text(&item, "videoUrl");
    assert!(reel.starts_with("https://"), "{reel}");
    assert_eq!(*app.host.links.borrow(), [reel]);
}

fn notes_sent(app: &Running) -> Vec<String> {
    let bodies = app.host.posted_to(ITEM_NOTE).into_iter();
    bodies
        .map(|body| {
            let body: Value = serde_json::from_str(&body).unwrap();
            assert_eq!(body["accountId"], MAIN);
            assert_eq!(body["id"], LEET_ID);
            text(&body, "note").to_owned()
        })
        .collect()
}

/// The one item with its box ticked, which is when its note can be written.
fn tick_the_rifle(app: &mut Running) {
    app.open_items();
    search(app, "Leet Museo");
    app.click(LEET);
}

#[gpui::test]
fn a_note_is_kept_changed_and_removed_across_restarts(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    tick_the_rifle(&mut app);
    app.click("Add note");
    app.type_text("Keep for the red side");
    app.press("enter");
    app.sync();
    assert_eq!(app.world.column(NOTES), ["Keep for the red side"]);
    assert_eq!(notes_sent(&app), ["Keep for the red side"]);

    let mut app = app.restart(cx);
    tick_the_rifle(&mut app);
    app.shows(&["Edit note", "Remove note"]);
    app.hides(&["Add note"]);
    app.click("Edit note");
    app.press(SELECT_ALL);
    app.type_text("Sell in spring");
    app.press("enter");
    app.sync();
    assert_eq!(app.world.column(NOTES), ["Sell in spring"]);
    app.click("Remove note");
    assert_eq!(app.world.column(NOTES), [""; 0]);
    assert_eq!(notes_sent(&app), ["Sell in spring", ""]);

    let mut app = app.restart(cx);
    tick_the_rifle(&mut app);
    app.shows(&["Add note"]);
    app.hides(&["Edit note", "Remove note"]);
    assert_eq!(app.world.column(NOTES), [""; 0]);
    // Steam has no part in a note.
    assert_eq!(app.world.steam.log(), [""; 0]);
}

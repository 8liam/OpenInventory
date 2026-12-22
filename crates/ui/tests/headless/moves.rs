//! Moves of items, from the tick in a list to what the server is asked for. A mistake here moves
//! somebody's real items, so every request is compared whole.

use crate::harness::{Answers, MAIN, Screen, Start, TRADE};
use gpui::{SharedString, TestAppContext};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::storage::config::storage_api::{ITEMS, TRANSFER, TRANSFER_CANCEL, TRANSFER_DISMISS};
use oi_core::storage::types::{AppSnapshot, TransferFailure, TransferState};
use oi_ui::state::Route;
use serde_json::{Value, json};
use std::time::Duration;

const PLAY_SKINS: &str = "40000000001";
const CASES: &str = "40000000002";
const NEARLY_FULL: &str = "40000000003";
const FACTORY_NEW: &str = "Elite Build (Factory New)";
const WELL_WORN: &str = "Elite Build (Well-Worn)";
const QUESTION: &str = "Move 2 items from Inventory to Play skins?";
/// Longer than a refetch waits for the news to settle.
const NEWS: Duration = Duration::from_secs(10);

/// The Items page with a search.
fn items(query: &str, cx: &mut TestAppContext) -> Screen {
    let mut screen = Screen::open(&Start::default(), cx);
    let query = SharedString::from(query.to_owned());
    screen.app(|app, cx| app.open_items(query, cx));
    screen
}

fn storage(unit: &str, cx: &mut TestAppContext) -> Screen {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.open_page(Route::Storage);
    screen.click(unit);
    screen
}

fn choose(screen: &mut Screen, destination: &str) {
    screen.click("Choose destination");
    screen.click(destination);
    screen.click("Move");
}

/// Two items on their way to a unit, up to the question.
fn ask(cx: &mut TestAppContext) -> Screen {
    let mut screen = items("Elite Build", cx);
    screen.click(WELL_WORN);
    screen.click(FACTORY_NEW);
    choose(&mut screen, "Play skins (13/1000)");
    screen.shows(&[QUESTION]);
    screen
}

/// What was asked of the server under `path` so far.
fn posted(screen: &Screen, path: &str) -> Vec<Value> {
    let bodies = screen.host.posted_to(path).into_iter();
    bodies
        .map(|body| serde_json::from_str(&body).unwrap())
        .collect()
}

fn the_two() -> Value {
    json!({
        "accountId": MAIN,
        "from": "inventory",
        "to": PLAY_SKINS,
        "itemIds": ["41000000224", "41000000245"],
    })
}

/// The news of the server, of which every one is newer than the last.
fn tell(screen: &mut Screen, change: impl FnOnce(&mut AppSnapshot)) {
    let mut state = screen.host.state();
    state.accounts[0].snapshot.revision += 100;
    change(&mut state);
    screen.show(&state);
    screen.wait(NEWS);
}

/// Leaves the items with these ids out of what the server says from now on.
fn take_away(screen: &Screen, ids: &[&str]) {
    let mut inventory: Value = screen.host.fetch(&format!(
        "{ITEMS}?account={MAIN}&currency=USD&marketplace=buff163"
    ));
    let items = inventory["items"].as_array_mut().unwrap();
    items.retain(|item| !ids.contains(&item["id"].as_str().unwrap()));
    screen.host.replace(ITEMS, inventory.to_string());
}

#[gpui::test]
fn items_go_from_the_inventory_to_the_chosen_unit(cx: &mut TestAppContext) {
    let mut screen = ask(cx);
    assert!(posted(&screen, TRANSFER).is_empty());
    screen.click("Confirm move");
    assert_eq!(posted(&screen, TRANSFER), [the_two()]);
    // The server took it, so nothing is ticked any more.
    screen.hides(&["2 selected", QUESTION]);
    let state = screen.host.state();
    screen.show(&state);
    screen.shows(&["Moving 0 of 2 from Inventory to Play skins", "Cancel"]);
}

#[gpui::test]
fn items_go_from_a_unit_to_the_inventory_or_to_another_unit(cx: &mut TestAppContext) {
    let mut screen = storage("Play skins", cx);
    screen.click("Asiimov (Well-Worn)");
    choose(&mut screen, "Inventory");
    screen.shows(&["Move 1 item from Play skins to Inventory?"]);
    screen.hides(&["Unit-to-unit moves pass through your inventory, one item at a time."]);
    screen.click("Confirm move");
    let to_inventory = json!({
        "accountId": MAIN,
        "from": PLAY_SKINS,
        "to": "inventory",
        "itemIds": ["41000000651"],
    });
    assert_eq!(posted(&screen, TRANSFER), [to_inventory]);

    let mut screen = storage("Cases & capsules", cx);
    screen.click("EMS Katowice 2014 Legends");
    choose(&mut screen, "Nearly full (999/1000)");
    screen.shows(&[
        "Move 1 item from Cases & capsules to Nearly full?",
        "Unit-to-unit moves pass through your inventory, one item at a time.",
    ]);
    screen.click("Confirm move");
    let to_unit = json!({
        "accountId": MAIN,
        "from": CASES,
        "to": NEARLY_FULL,
        "itemIds": ["41000000728"],
    });
    assert_eq!(posted(&screen, TRANSFER), [to_unit]);
}

#[gpui::test]
fn a_move_is_asked_for_once_however_often_it_is_confirmed(cx: &mut TestAppContext) {
    let mut screen = ask(cx);
    screen.host.answers.set(Answers::Held);
    screen.click("Confirm move");
    screen.click("Confirm move");
    screen.strike("enter");
    assert_eq!(posted(&screen, TRANSFER).len(), 1);
    // Another selection does not get around the first answer.
    screen.click("Clear");
    screen.click(FACTORY_NEW);
    screen.click("Choose destination");
    screen.click("Play skins (13/1000)");
    screen.click("Move");
    if screen.find("Confirm move").is_some() {
        screen.click("Confirm move");
    }
    assert_eq!(posted(&screen, TRANSFER).len(), 1);
    screen.host.pass_held();
    screen.settle();
    screen.hides(&["1 selected"]);
    assert_eq!(posted(&screen, TRANSFER).len(), 1);
}

#[gpui::test]
fn a_unit_without_room_for_all_of_them_cannot_be_chosen(cx: &mut TestAppContext) {
    let mut screen = items("Elite Build", cx);
    screen.click(FACTORY_NEW);
    screen.click(WELL_WORN);
    screen.click("Choose destination");
    screen.click("Nearly full (999/1000) \u{b7} full");
    screen.press("escape");
    screen.click("Move");
    screen.hides(&["Confirm move"]);
    // One still fits.
    screen.click(WELL_WORN);
    choose(&mut screen, "Nearly full (999/1000)");
    screen.click("Confirm move");
    let one = json!({
        "accountId": MAIN,
        "from": "inventory",
        "to": NEARLY_FULL,
        "itemIds": ["41000000224"],
    });
    assert_eq!(posted(&screen, TRANSFER), [one]);
}

#[gpui::test]
fn a_unit_that_fills_up_takes_the_question_back(cx: &mut TestAppContext) {
    let mut screen = ask(cx);
    tell(&mut screen, |state| {
        state.accounts[0].snapshot.units[0].item_count = 999;
    });
    screen.shows(&["2 selected"]);
    screen.hides(&["Confirm move"]);
    assert!(posted(&screen, TRANSFER).is_empty());
}

#[gpui::test]
fn a_refused_move_says_why_and_keeps_the_selection(cx: &mut TestAppContext) {
    let mut screen = ask(cx);
    // Another device started a move in the meantime.
    screen.host.answers.set(Answers::Failure);
    screen.click("Confirm move");
    screen.shows(&["The price list is unreadable", QUESTION, "2 selected"]);
    screen.host.answers.set(Answers::FromServer);
    screen.click("Confirm move");
    assert_eq!(posted(&screen, TRANSFER), [the_two(), the_two()]);
    screen.hides(&["2 selected"]);
}

#[gpui::test]
fn what_left_the_list_is_not_moved(cx: &mut TestAppContext) {
    let mut screen = ask(cx);
    take_away(&screen, &["41000000245"]);
    tell(&mut screen, |_| {});
    screen.hides(&[WELL_WORN, QUESTION]);
    screen.shows(&["1 selected", "Move 1 item from Inventory to Play skins?"]);
    screen.click("Confirm move");
    let one = json!({
        "accountId": MAIN,
        "from": "inventory",
        "to": PLAY_SKINS,
        "itemIds": ["41000000224"],
    });
    assert_eq!(posted(&screen, TRANSFER), [one]);
}

#[gpui::test]
fn nothing_is_moved_once_everything_left_the_list(cx: &mut TestAppContext) {
    let mut screen = ask(cx);
    take_away(&screen, &["41000000224", "41000000245"]);
    tell(&mut screen, |_| {});
    screen.hides(&["Confirm move", "2 selected"]);
    screen.strike("enter");
    assert!(posted(&screen, TRANSFER).is_empty());
}

#[gpui::test]
fn what_a_filter_hides_is_not_moved(cx: &mut TestAppContext) {
    let mut screen = items("Elite Build", cx);
    screen.click(FACTORY_NEW);
    screen.click(WELL_WORN);
    screen.click("Search items");
    screen.press("end");
    screen.type_text(" (factory");
    screen.shows(&["1 row", FACTORY_NEW, "1 selected"]);
    screen.hides(&[WELL_WORN]);
    choose(&mut screen, "Play skins (13/1000)");
    screen.click("Confirm move");
    let body = &posted(&screen, TRANSFER)[0];
    assert_eq!(body["itemIds"], json!(["41000000224"]));
}

#[gpui::test]
fn an_account_that_moves_items_already_takes_no_other_move(cx: &mut TestAppContext) {
    let mut screen = ask(cx);
    tell(&mut screen, |state| {
        state.accounts[0].snapshot.transfer = TransferState::Running {
            total: 12,
            done: 5,
            from_name: "Inventory".to_owned(),
            to_name: "Play skins".to_owned(),
            plan: None,
        };
    });
    screen.shows(&["A transfer is running."]);
    if screen.find("Confirm move").is_some() {
        screen.click("Confirm move");
    }
    screen.strike("enter");
    assert!(posted(&screen, TRANSFER).is_empty());
}

#[gpui::test]
fn a_lost_connection_does_not_repeat_a_move(cx: &mut TestAppContext) {
    let mut screen = ask(cx);
    screen.host.answers.set(Answers::Held);
    screen.click("Confirm move");
    screen.host.drop_stream();
    screen.host.fail_held();
    screen.settle();
    // Nobody knows whether the server took it. It is not sent again by itself.
    screen.shows(&["2 selected", QUESTION]);
    screen.host.answers.set(Answers::FromServer);
    screen.wait(Duration::from_secs(60));
    assert_eq!(posted(&screen, TRANSFER).len(), 1);
    // The news after the reconnect says that it did, so it cannot be sent by hand either.
    tell(&mut screen, |state| {
        state.accounts[0].snapshot.transfer = TransferState::Running {
            total: 2,
            done: 1,
            from_name: "Inventory".to_owned(),
            to_name: "Play skins".to_owned(),
            plan: None,
        };
    });
    screen.shows(&["Moving 1 of 2 from Inventory to Play skins"]);
    screen.click("Confirm move");
    assert_eq!(posted(&screen, TRANSFER).len(), 1);
}

#[gpui::test]
fn items_of_two_accounts_or_two_places_do_not_move_together(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.app(|app, cx| app.open_items("chroma".into(), cx));
    screen.click("Select all rows");
    screen.shows(&[oi_core::copy::accounts::MIXED_ACCOUNTS]);
    screen.click("Move");
    screen.hides(&["Confirm move"]);

    let mut screen = items("Chroma 2 Case", cx);
    screen.click("Select all rows");
    screen.shows(&["Select items from one location at a time to move them."]);
    screen.click("Move");
    screen.hides(&["Confirm move"]);
    assert!(posted(&screen, TRANSFER).is_empty());
}

#[gpui::test]
fn an_item_moves_within_its_own_account(cx: &mut TestAppContext) {
    let start = Start {
        account: TRADE,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.app(|app, cx| app.select_account(ALL_ACCOUNTS, cx));
    let inventory: Value = screen.host.fetch(&format!("{ITEMS}?account={TRADE}"));
    let item = inventory["items"].as_array().unwrap();
    let mut item = item.iter().filter(|item| item["locationId"] == "inventory");
    let item = item.next().unwrap();
    let name = item["name"].as_str().unwrap().to_owned();
    screen.app(|app, cx| app.open_items(name.into(), cx));
    screen.click("Filter by account");
    let trade = "A very long Steam persona name";
    screen.click(trade);
    screen.click("Select all rows");
    screen.shows(&["1 selected"]);
    // The units of the other account are not offered.
    screen.click("Choose destination");
    screen.hides(&["Play skins (13/1000)"]);
    screen.click("Trade stock (3/1000)");
    screen.click("Move");
    screen.click("Confirm move");
    let body = &posted(&screen, TRANSFER)[0];
    assert_eq!(body["accountId"], TRADE);
    assert_eq!(body["to"], "40000000011");
    assert_eq!(body["itemIds"], json!([item["id"]]));
}

#[gpui::test]
fn a_running_move_is_cancelled_once(cx: &mut TestAppContext) {
    let start = Start {
        scenario: "transfer-running",
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.shows(&["Moving 5 of 12 from Inventory to Play skins", "Parity Main"]);
    screen.host.answers.set(Answers::Held);
    screen.click("Cancel");
    screen.shows(&["Stopping after this item\u{2026}"]);
    screen.click("Stopping after this item\u{2026}");
    let main = json!({ "accountId": MAIN });
    assert_eq!(
        posted(&screen, TRANSFER_CANCEL),
        std::slice::from_ref(&main)
    );
    screen.host.fail_held();
    screen.settle();
    screen.shows(&["Could not cancel the move. Try again."]);
    screen.host.answers.set(Answers::FromServer);
    screen.click("Cancel");
    assert_eq!(posted(&screen, TRANSFER_CANCEL), [main.clone(), main]);
    let state = screen.host.state();
    screen.show(&state);
    screen.shows(&["Moved 5 of 12 to Play skins \u{b7} Cancelled."]);
}

#[gpui::test]
fn a_move_that_failed_half_way_says_what_stayed(cx: &mut TestAppContext) {
    let start = Start {
        scenario: "transfer-failed",
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.shows(&[
        "Moved 10 of 12 to Nearly full",
        "AK-47 | Redline (Field-Tested): The destination storage unit is full; the item was left in your inventory",
        "Chroma 2 Case: The Game Coordinator did not confirm the move in time",
    ]);
    tell(&mut screen, |state| {
        let snapshot = &mut state.accounts[0].snapshot;
        let TransferState::Finished { failures, .. } = &mut snapshot.transfer else {
            panic!("the move is over");
        };
        let failure = |number| TransferFailure {
            item_id: format!("{number}"),
            name: format!("Item {number}"),
            reason: "Lost".to_owned(),
        };
        *failures = (1..=6).map(failure).collect();
    });
    screen.shows(&["Item 4: Lost", "\u{2026}and 2 more"]);
    screen.hides(&["Item 5: Lost"]);
    screen.click("Dismiss");
    assert_eq!(
        posted(&screen, TRANSFER_DISMISS),
        [json!({ "accountId": MAIN })]
    );
    let state = screen.host.state();
    screen.show(&state);
    screen.hides(&["Moved 10 of 12 to Nearly full", "Dismiss"]);
}

#[gpui::test]
fn a_destination_does_not_carry_over_to_items_from_another_place(cx: &mut TestAppContext) {
    const OWN: &str = "Redline (Field-Tested) \u{201c}Line in the sand \u{1f7e5}\u{201d}";
    let mut screen = items("Redline", cx);
    screen.click(OWN);
    screen.click("Choose destination");
    screen.click("Cases & capsules (9/1000)");
    screen.hides(&["Choose destination"]);
    // From the inventory to a storage unit, by way of a selection from both.
    screen.click("Redline (Minimal Wear)");
    screen.click(OWN);
    screen.shows(&["1 selected", "Choose destination"]);
    screen.click("Move");
    screen.hides(&["Confirm move"]);
    assert!(posted(&screen, TRANSFER).is_empty());
}

/// The items of the last request, whatever order the list had them in.
fn last_asked(screen: &Screen) -> Vec<String> {
    let asked = posted(screen, TRANSFER).pop().unwrap();
    assert_eq!(asked["accountId"], MAIN);
    assert_eq!(asked["from"], PLAY_SKINS);
    assert_eq!(asked["to"], "inventory");
    let mut ids: Vec<String> = serde_json::from_value(asked["itemIds"].clone()).unwrap();
    ids.sort();
    ids
}

/// Steam refuses the second of three items, and the server then leaves the third alone.
#[gpui::test]
fn a_full_inventory_ends_the_move_and_leaves_the_rest_to_choose(cx: &mut TestAppContext) {
    const ASIIMOV: &str = "Asiimov (Well-Worn)";
    const ROYAL_BLUE: &str = "Royal Blue (Field-Tested)";
    const WORN_REDLINE: &str = "Redline (Battle-Scarred)";
    let mut screen = storage("Play skins", cx);
    for name in [ASIIMOV, ROYAL_BLUE, WORN_REDLINE] {
        screen.click(name);
    }
    choose(&mut screen, "Inventory");
    screen.click("Confirm move");
    let all = ["41000000637", "41000000644", "41000000651"];
    assert_eq!(last_asked(&screen), all);
    screen.hides(&["3 selected"]);
    // Another item is ticked while the move runs. It is no part of it.
    let state = screen.host.state();
    screen.show(&state);
    screen.click("Redline (Minimal Wear)");
    screen.shows(&["1 selected"]);
    take_away(&screen, &["41000000651"]);
    tell(&mut screen, |state| {
        let snapshot = &mut state.accounts[0].snapshot;
        snapshot.units[0].item_count = 12;
        snapshot.transfer = TransferState::Finished {
            total: 3,
            done: 1,
            from_name: "Play skins".to_owned(),
            to_name: "Inventory".to_owned(),
            cancelled: false,
            failures: vec![TransferFailure {
                item_id: "41000000644".to_owned(),
                name: "USP-S | Royal Blue (Field-Tested)".to_owned(),
                reason: "Your inventory is full".to_owned(),
            }],
            plan: None,
        };
    });
    screen.shows(&[
        "Moved 1 of 3 to Inventory",
        "USP-S | Royal Blue (Field-Tested): Your inventory is full",
        "1 selected",
        ROYAL_BLUE,
        WORN_REDLINE,
    ]);
    screen.hides(&[ASIIMOV]);
    // Nothing goes again by itself, and what stayed can be asked for again.
    assert_eq!(posted(&screen, TRANSFER).len(), 1);
    screen.click(ROYAL_BLUE);
    screen.shows(&["2 selected"]);
    choose(&mut screen, "Inventory");
    screen.click("Confirm move");
    assert_eq!(posted(&screen, TRANSFER).len(), 2);
    assert_eq!(last_asked(&screen), ["41000000630", "41000000644"]);
}

#[gpui::test]
fn an_account_that_loses_steam_takes_its_items_off_the_screen(cx: &mut TestAppContext) {
    let mut screen = ask(cx);
    tell(&mut screen, |state| {
        state.accounts[0].snapshot.auth = oi_core::storage::types::AuthState::Error {
            message: "The saved login expired".to_owned(),
        };
    });
    screen.shows(&["The saved login expired"]);
    screen.hides(&["Confirm move", "2 selected"]);
    screen.strike("enter");
    assert!(posted(&screen, TRANSFER).is_empty());
}

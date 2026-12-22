//! The Storage page: the units, their contents, their names, and reloading them.

use crate::harness::{Answers, MAIN, NARROW, Screen, Start};
use gpui::{TestAppContext, px};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::storage::config::storage_api::{ITEMS, RENAME_UNIT};
use oi_core::storage::types::AppSnapshot;
use oi_ui::state::Route;
use serde_json::{Value, json};
use std::time::Duration;

const PLAY_SKINS: &str = " · 13 items · Value ";
const CASES: &str = " · 9 items · Value ";
const LEGENDS: &str = "EMS Katowice 2014 Legends";
const ROYAL_BLUE: &str = "Royal Blue (Field-Tested)";
const EMPTY: &str = "This unit is empty.";
const RELOAD_FAILED: &str = "Couldn't reload storage units";

fn open(start: &Start<'_>, cx: &mut TestAppContext) -> Screen {
    let mut screen = Screen::open(start, cx);
    screen.open_page(Route::Storage);
    screen
}

fn tell(screen: &mut Screen, change: impl FnOnce(&mut AppSnapshot)) {
    let mut state = screen.host.state();
    state.accounts[0].snapshot.revision += 100;
    change(&mut state);
    screen.show(&state);
}

#[gpui::test]
fn the_first_unit_is_open_and_another_one_can_be(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.shows(&[
        PLAY_SKINS,
        "$312.40",
        ROYAL_BLUE,
        "13 / 1,000",
        "999 / 1,000",
    ]);
    screen.hides(&[LEGENDS]);
    screen.click(ROYAL_BLUE);
    screen.shows(&["1 selected"]);
    screen.click("Cases & capsules");
    screen.shows(&[CASES, LEGENDS]);
    screen.hides(&[ROYAL_BLUE, "1 selected"]);
    // The tick is gone, not only hidden.
    screen.click("Play skins");
    screen.shows(&[ROYAL_BLUE]);
    screen.hides(&["1 selected"]);
}

#[gpui::test]
fn a_unit_is_chosen_with_the_keyboard_too(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("Cases & capsules");
    // Over its pencil to the next card.
    screen.press("tab tab");
    screen.strike("enter");
    screen.shows(&[" · 999 items · Value ", "Welcome to the Clutch"]);
}

#[gpui::test]
fn a_unit_with_nothing_in_it_says_so(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("Empty unit");
    screen.shows(&[EMPTY, " · 0 items · Value ", "$0.00", "0 / 1,000"]);
}

#[gpui::test]
fn a_unit_that_still_loads_is_not_called_empty(cx: &mut TestAppContext) {
    let start = Start {
        scenario: "loading-units",
        ..Start::default()
    };
    let mut screen = open(&start, cx);
    screen.shows(&["$312.40", ROYAL_BLUE, "Loading units…"]);
    screen.click("Cases & capsules");
    screen.hides(&[EMPTY, "Select a unit to see what's inside."]);
    // The Game Coordinator gave up on it.
    tell(&mut screen, |state| {
        state.accounts[0].snapshot.loading_units = false;
    });
    screen.shows(&["Select a unit to see what's inside.", "Reload units"]);
    screen.hides(&[EMPTY]);
}

#[gpui::test]
fn a_unit_waits_for_the_items_it_says_it_has(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("Empty unit");
    screen.shows(&[EMPTY]);
    // Three items arrived, and the list of items is older than that.
    tell(&mut screen, |state| {
        state.accounts[0].snapshot.units[3].item_count = 3;
    });
    screen.shows(&[" · 3 items · Value "]);
    screen.hides(&[EMPTY]);
    // The newer list has none of them either, so that is how it is.
    screen.wait(Duration::from_secs(10));
    screen.shows(&[EMPTY]);
}

#[gpui::test]
fn a_unit_that_goes_away_makes_room_for_the_first(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("Cases & capsules");
    screen.shows(&[LEGENDS]);
    tell(&mut screen, |state| {
        state.accounts[0].snapshot.units.remove(1);
    });
    screen.shows(&[PLAY_SKINS, ROYAL_BLUE]);
    screen.hides(&[LEGENDS, "Cases & capsules"]);
    tell(&mut screen, |state| {
        state.accounts[0].snapshot.units.clear()
    });
    screen.shows(&["No storage units found on this account."]);
    screen.click("Organise…");
    screen.shows(&["No storage units found on this account.", "Organise…"]);
}

#[gpui::test]
fn a_unit_gets_another_name(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("Rename storage unit: Cases & capsules");
    // The pencil is not the card.
    screen.shows(&[PLAY_SKINS, "Storage unit name"]);
    screen.press("cmd-a ctrl-a");
    screen.type_text("  Boxes ");
    screen.host.answers.set(Answers::Held);
    screen.press("enter");
    screen.click("Save name");
    let body = json!({ "accountId": MAIN, "id": "40000000002", "name": "Boxes" });
    let posted = screen.host.posted_to(RENAME_UNIT);
    let posted: Vec<Value> = posted
        .iter()
        .map(|body| serde_json::from_str(body).unwrap())
        .collect();
    assert_eq!(posted, [body]);
    screen.host.fail_held();
    screen.settle();
    screen.shows(&["The price list is unreadable", "Storage unit name"]);
    screen.host.answers.set(Answers::FromServer);
    screen.click("Save name");
    screen.hides(&["Storage unit name"]);
    let state = screen.host.state();
    screen.show(&state);
    screen.shows(&["Boxes"]);
    screen.hides(&["Cases & capsules"]);
}

#[gpui::test]
fn the_same_or_no_name_is_not_sent(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("Rename storage unit: Empty unit");
    screen.press("enter");
    screen.hides(&["Storage unit name"]);
    screen.click("Rename storage unit: Empty unit");
    screen.type_text("Other");
    screen.press("escape");
    screen.hides(&["Storage unit name"]);
    assert!(screen.host.posted_to(RENAME_UNIT).is_empty());
}

#[gpui::test]
fn a_reload_is_asked_for_once_and_says_when_it_failed(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.host.posted.borrow_mut().clear();
    screen.host.answers.set(Answers::Held);
    screen.click("Reload units");
    screen.click("Loading units…");
    let posted = screen.host.posted.borrow().clone();
    let [request] = &posted[..] else {
        panic!("asked for {posted:?}");
    };
    assert_eq!(
        request.path,
        "/api/refresh?currency=USD&marketplace=buff163"
    );
    let body: Value = serde_json::from_str(request.body.as_deref().unwrap()).unwrap();
    assert_eq!(body, json!({ "accountId": MAIN }));
    screen.host.fail_held();
    screen.settle();
    screen.shows(&[RELOAD_FAILED, "The price list is unreadable", ROYAL_BLUE]);
    screen.click("Try again");
    // It stays while the next try runs.
    screen.shows(&[RELOAD_FAILED, "Loading units…"]);
    screen.host.answers.set(Answers::FromServer);
    screen.host.pass_held();
    screen.settle();
    screen.hides(&[RELOAD_FAILED]);
    // The focus went from the button that is gone to the one that is not.
    screen.host.posted.borrow_mut().clear();
    screen.strike("enter");
    assert_eq!(screen.host.posted.borrow().len(), 1);
}

#[gpui::test]
fn a_lost_connection_leaves_the_units_and_what_was_chosen(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.click("Cases & capsules");
    screen.host.drop_stream();
    screen.settle();
    screen.shows(&["Retry now", LEGENDS]);
    screen.wait(Duration::from_secs(60));
    let state = screen.host.state();
    screen.show(&state);
    screen.hides(&["Retry now"]);
    screen.shows(&[CASES, LEGENDS]);
}

#[gpui::test]
fn a_failed_load_has_no_empty_units(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.host.answers.set(Answers::Failure);
    screen.open_page(Route::Storage);
    screen.shows(&["Couldn't load this page", "The price list is unreadable"]);
    screen.hides(&[EMPTY, "Play skins"]);
    screen.host.answers.set(Answers::FromServer);
    screen.click("Try again");
    screen.shows(&[PLAY_SKINS, ROYAL_BLUE]);
}

#[gpui::test]
fn a_narrow_window_has_the_units_in_a_row(cx: &mut TestAppContext) {
    let start = Start {
        window: NARROW,
        ..Start::default()
    };
    let mut screen = open(&start, cx);
    let (first, second) = (screen.at("13 items"), screen.at("9 items"));
    assert_eq!(first.top(), second.top());
    assert_eq!(second.left() - first.left(), px(256.0 + 8.0));
    screen.click("+3 more");
    // The next card is whole now, and has the focus.
    let second = screen.at("9 items");
    assert!(
        second.left() > px(16.0) && second.right() < px(374.0),
        "{second:?}"
    );
    screen.strike("enter");
    screen.shows(&[CASES, "+2 more"]);
    screen.click("+2 more");
    screen.click("+1 more");
    screen.hides(&["+1 more"]);
    screen.resize((1440.0, 900.0));
    let (first, second) = (screen.at("13 items"), screen.at("9 items"));
    assert_eq!(first.left(), second.left());
    assert!(first.top() < second.top());
}

#[gpui::test]
fn units_belong_to_one_account(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = open(&start, cx);
    screen.shows(&["Storage units", "Choose an account"]);
    screen.hides(&["Play skins", "Reload units"]);
    screen.app(|app, cx| app.select_account(crate::harness::TRADE, cx));
    screen.shows(&["Trade stock", " · 3 items · Value "]);
}

#[gpui::test]
fn the_server_is_asked_for_the_account_on_screen(cx: &mut TestAppContext) {
    let mut screen = open(&Start::default(), cx);
    screen.host.replace(
        ITEMS,
        json!({ "items": [], "currency": "USD", "priceUpdatedAt": null }).to_string(),
    );
    tell(&mut screen, |_| {});
    screen.wait(Duration::from_secs(10));
    // The Game Coordinator handed over nothing: that is an answer, not a wait.
    screen.shows(&[EMPTY, "$0.00"]);
}

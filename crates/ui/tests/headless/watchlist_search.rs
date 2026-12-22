//! The search of the watchlist: when it asks, what it shows, and adding a result.

use crate::harness::{Answers, Rule, Screen, Start};
use gpui::{TestAppContext, px};
use oi_core::settings::config::Currency;
use oi_core::watchlist::types::WatchlistSearchResponse;
use oi_ui::platform::Request;
use oi_ui::state::Route;
use std::time::Duration;

const SEARCH: &str = "/api/watchlist/search";
const ADD: &str = "/api/watchlist/add";
const REMOVE: &str = "/api/watchlist/remove";
const FIELD: &str = "Search market items";
const HINT: &str = "Type at least 2 characters to search.";
const KARAMBITS: &str = "/api/watchlist/search?q=karambit&currency=USD&marketplace=buff163";
const ADD_KARAMBIT: &str = "Add ★ Karambit to the watchlist";
const KARAMBIT_ADDED: &str = "★ Karambit is on the watchlist";
const PAUSE: Duration = Duration::from_millis(250);
/// The list is fetched again a moment after what changed it.
const REFETCH: Duration = Duration::from_millis(600);

/// The page with the focus in the field.
fn open(cx: &mut TestAppContext) -> Screen {
    let start = Start {
        settings: r#"{"currency":"USD","marketplace":"buff163"}"#,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.open_page(Route::Watchlist);
    screen.click(FIELD);
    screen
}

fn search(words: &str, cx: &mut TestAppContext) -> Screen {
    let mut screen = open(cx);
    screen.type_text(words);
    screen.wait(PAUSE);
    screen
}

#[gpui::test]
fn it_asks_for_more_characters_and_does_not_search_below_the_minimum(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.hides(&[HINT]);
    // Spaces around it do not make it longer.
    screen.type_text(" a ");
    screen.shows(&[HINT]);
    screen.wait(PAUSE);
    assert!(screen.host.asked_for(SEARCH).is_empty());
    screen.press("escape");
    screen.hides(&[HINT]);
    screen.type_text("  ");
    screen.hides(&[HINT]);
}

#[gpui::test]
fn it_searches_once_typing_pauses_and_lists_results_with_prices(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    for typed in ["ka", "ram", "bit"] {
        screen.type_text(typed);
        screen.shows(&["Searching"]);
        screen.wait(PAUSE / 2);
    }
    assert!(screen.host.asked_for(SEARCH).is_empty());
    screen.wait(PAUSE / 2);
    assert_eq!(screen.host.asked_for(SEARCH), [KARAMBITS]);
    let found: WatchlistSearchResponse = screen.host.fetch(KARAMBITS);
    let count = format!("{} results", found.results.len());
    screen.shows(&[&count, "$847.73", ADD_KARAMBIT]);
    screen.hides(&["Searching"]);
}

#[gpui::test]
fn a_result_without_a_price_and_a_search_without_results_say_so(cx: &mut TestAppContext) {
    let mut screen = search("headhunter", cx);
    screen.shows(&["No price"]);
    screen.press("escape");
    screen.hides(&["No price"]);
    screen.type_text("no such item");
    screen.wait(PAUSE);
    screen.shows(&["No market items match that search."]);
}

#[gpui::test]
fn an_answer_to_an_older_query_is_dropped(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.answers.set(Answers::Held);
    screen.type_text("karam");
    screen.wait(PAUSE);
    assert_eq!(screen.host.asked_for(SEARCH).len(), 1);
    screen.host.answers.set(Answers::FromServer);
    screen.type_text("bit");
    screen.wait(PAUSE);
    screen.shows(&[ADD_KARAMBIT]);
    screen.host.fail_held();
    screen.settle();
    screen.shows(&[ADD_KARAMBIT]);
    screen.hides(&["Searching"]);
}

#[gpui::test]
fn other_prices_ask_again(cx: &mut TestAppContext) {
    let mut screen = search("karambit", cx);
    screen.shows(&["$847.73"]);
    screen.app(|app, cx| app.change_settings(|settings| settings.currency = Currency::Eur, cx));
    screen.shows(&["Searching"]);
    screen.wait(PAUSE);
    let euros = "/api/watchlist/search?q=karambit&currency=EUR&marketplace=buff163";
    assert_eq!(screen.host.asked_for(SEARCH), [KARAMBITS, euros]);
    screen.shows(&[ADD_KARAMBIT]);
    screen.hides(&["$847.73"]);
}

#[gpui::test]
fn what_is_on_the_list_shows_as_added(cx: &mut TestAppContext) {
    let mut screen = search("karambit", cx);
    screen.shows(&["★ Karambit | Doppler (Factory New) is on the watchlist"]);
    screen.hides(&["Add ★ Karambit | Doppler (Factory New) to the watchlist"]);
}

#[gpui::test]
fn an_item_is_added_once_and_its_button_keeps_the_focus(cx: &mut TestAppContext) {
    let mut screen = search("karambit", cx);
    screen.host.script.set(ADD, Rule::Hold);
    screen.click(ADD_KARAMBIT);
    screen.shows(&["Adding"]);
    let focus = screen.cx.update(|window, cx| window.focused(cx));
    assert!(focus.is_some());
    screen.click(ADD_KARAMBIT);
    let body = r#"{"marketHashName":"★ Karambit","currency":"USD","marketplace":"buff163"}"#;
    assert_eq!(screen.host.posted_to(ADD), [body]);
    screen.host.let_through(ADD);
    screen.settle();
    // Before the list is fetched again.
    screen.shows(&[KARAMBIT_ADDED, "8 rows"]);
    screen.hides(&["Adding"]);
    assert_eq!(screen.cx.update(|window, cx| window.focused(cx)), focus);
    screen.strike("enter");
    assert_eq!(screen.host.posted_to(ADD).len(), 1);
    screen.wait(REFETCH);
    screen.shows(&[KARAMBIT_ADDED, "9 rows"]);
}

#[gpui::test]
fn a_failed_add_says_why_and_can_be_tried_again(cx: &mut TestAppContext) {
    let mut screen = search("karambit", cx);
    screen.host.answers.set(Answers::Failure);
    screen.click(ADD_KARAMBIT);
    let why = "Couldn't add ★ Karambit. The price list is unreadable";
    screen.shows(&[why, ADD_KARAMBIT]);
    screen.host.answers.set(Answers::FromServer);
    screen.click(ADD_KARAMBIT);
    screen.hides(&[why, ADD_KARAMBIT]);
    screen.shows(&[KARAMBIT_ADDED]);
}

#[gpui::test]
fn a_failed_search_says_why(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.answers.set(Answers::Failure);
    screen.type_text("karambit");
    screen.wait(PAUSE);
    screen.shows(&["Search failed. The price list is unreadable"]);
    screen.hides(&["Searching"]);
}

#[gpui::test]
fn an_item_added_then_removed_can_be_added_again(cx: &mut TestAppContext) {
    let mut screen = search("karambit", cx);
    screen.click(ADD_KARAMBIT);
    screen.wait(REFETCH);
    screen.click("Remove ★ Karambit from the watchlist");
    screen.shows(&[KARAMBIT_ADDED]);
    screen.wait(REFETCH);
    screen.shows(&[ADD_KARAMBIT, "8 rows"]);
    screen.hides(&[KARAMBIT_ADDED]);
}

/// The only list that arrives lacks the item already.
#[gpui::test]
fn an_item_removed_before_the_list_arrives_does_not_stay_added(cx: &mut TestAppContext) {
    let mut screen = search("karambit", cx);
    screen.click(ADD_KARAMBIT);
    screen.shows(&[KARAMBIT_ADDED]);
    let removal = Request {
        path: REMOVE.to_owned(),
        body: Some(r#"{"marketHashName":"★ Karambit"}"#.to_owned()),
    };
    screen.host.carry_out(removal).unwrap();
    screen.wait(REFETCH);
    screen.shows(&[ADD_KARAMBIT]);
    screen.hides(&[KARAMBIT_ADDED]);
}

#[gpui::test]
fn escape_clears_the_query(cx: &mut TestAppContext) {
    let mut screen = search("karambit", cx);
    screen.shows(&[ADD_KARAMBIT, "Clear"]);
    screen.press("escape");
    screen.hides(&[ADD_KARAMBIT, "Clear", "Searching"]);
}

#[gpui::test]
fn tab_brings_the_result_it_reaches_into_view(cx: &mut TestAppContext) {
    let mut screen = search("karambit", cx);
    let found: WatchlistSearchResponse = screen.host.fetch(KARAMBITS);
    let last_name = &found.results.last().unwrap().market_hash_name;
    let last = format!("Add {last_name} to the watchlist");
    let bottom = screen.at(FIELD).bottom() + px(340.0);
    assert!(screen.at(&last).bottom() > bottom);
    // Tab passes over the button that empties the field.
    for _ in 0..found.results.len() {
        screen.press("tab");
    }
    assert!(screen.at(&last).bottom() < bottom);
    screen.strike("enter");
    let posted = screen.host.posted_to(ADD);
    assert_eq!(posted.len(), 1);
    assert!(posted[0].contains(last_name), "{posted:?}");
}

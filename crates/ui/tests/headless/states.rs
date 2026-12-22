use crate::harness::{Answers, NARROW, Screen, Start};
use gpui::{TestAppContext, px};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::storage::types::AuthState;
use std::time::Duration;

const TOTAL: &str = "$244,190.08";
const RECONNECTING: &str = "Lost the live connection to the server. Reconnecting… Showing data from Nov 18, 9:30 AM (just now).";

#[gpui::test]
fn the_frame_waits_for_the_server(cx: &mut TestAppContext) {
    let mut screen = Screen::waiting(&Start::default(), cx);
    screen.shows(&["OpenInventory", "Dashboard", "Watchlist"]);
    screen.hides(&["Refresh", "Can't reach the OpenInventory server"]);
}

#[gpui::test]
fn the_page_keeps_its_title_while_its_data_loads(cx: &mut TestAppContext) {
    let mut screen = Screen::waiting(&Start::default(), cx);
    let state = screen.settled_state();
    screen.host.answers.set(Answers::Never);
    screen.show(&state);
    screen.shows(&["Account: Parity Main", "Refresh", "Breakdown", "Insights"]);
    screen.hides(&["CSV", "Sticker", TOTAL]);
}

#[gpui::test]
fn a_failed_load_says_why_and_can_be_tried_again(cx: &mut TestAppContext) {
    let mut screen = Screen::waiting(&Start::default(), cx);
    let state = screen.settled_state();
    screen.host.answers.set(Answers::Failure);
    screen.show(&state);
    screen.shows(&["Couldn't load this page", "The price list is unreadable"]);
    screen.host.answers.set(Answers::FromServer);
    screen.click("Try again");
    screen.shows(&[TOTAL]);
    screen.hides(&["Couldn't load this page"]);
}

#[gpui::test]
fn units_that_still_load_are_counted_and_block_a_refresh(cx: &mut TestAppContext) {
    let start = Start {
        scenario: "loading-units",
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.shows(&[
        "$214,194.16",
        "$312.40",
        "1/4 units",
        "95",
        "Loading storage units…",
    ]);
    screen.host.posted.borrow_mut().clear();
    screen.click("Refresh");
    assert!(screen.host.posted.borrow().is_empty());
}

#[gpui::test]
fn an_account_with_nothing_in_it_has_no_charms_and_no_minus_sign(cx: &mut TestAppContext) {
    let start = Start {
        scenario: "empty",
        account: "76561198000000003",
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.shows(&["Freshly added", "$0.00", "0/0 units"]);
    screen.hides(&["-$0.00", "Charms", "CSV"]);
}

#[gpui::test]
fn a_breakdown_of_nothing_is_its_tabs_over_an_empty_list(cx: &mut TestAppContext) {
    let start = Start {
        scenario: "empty",
        account: "76561198000000003",
        window: NARROW,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    let gap = screen.at("Insights").top() - screen.at("Location").center().y;
    // Half a tab and its frame, the gap, the list's line, the card's end, the gap between the
    // cards, and the next card's start. As in the React app.
    assert_eq!(gap, px(15.0 + 20.0 + 1.0 + 17.0 + 16.0 + 15.0));
}

#[gpui::test]
fn a_dropped_connection_keeps_the_data_and_is_opened_again(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.hides(&["Retry now"]);
    screen.host.drop_stream();
    screen.settle();
    screen.shows(&[TOTAL, RECONNECTING, "Retry now"]);
    assert_eq!(screen.host.streams_opened(), 1);
    screen.wait(Duration::from_secs(60));
    assert_eq!(screen.host.streams_opened(), 2);
    let state = screen.host.state();
    screen.show(&state);
    screen.hides(&["Retry now"]);
}

#[gpui::test]
fn a_server_that_is_down_or_makes_no_sense_is_not_waited_for(cx: &mut TestAppContext) {
    let mut screen = Screen::waiting(&Start::default(), cx);
    screen.host.drop_stream();
    screen.settle();
    screen.shows(&["Can't reach the OpenInventory server"]);
    screen.click("Try again");
    screen.hides(&["Can't reach the OpenInventory server"]);
    assert_eq!(screen.host.streams_opened(), 2);
    screen.host.send_text(r#"{"accounts":"none"}"#);
    screen.settle();
    screen.shows(&["Can't reach the OpenInventory server"]);
}

#[gpui::test]
fn an_account_that_is_not_connected_stands_in_for_its_page(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    let mut state = screen.host.state();
    state.accounts[0].snapshot.auth = AuthState::Error {
        message: "The saved login expired".to_owned(),
    };
    screen.show(&state);
    screen.shows(&["The saved login expired", "Reconnect"]);
    screen.hides(&[TOTAL]);
    screen.host.posted.borrow_mut().clear();
    screen.click("Reconnect");
    assert_eq!(screen.host.posted.borrow().len(), 1);
}

#[gpui::test]
fn with_all_accounts_the_connected_ones_still_show(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    let mut state = screen.host.state();
    let message = "Steam is down".to_owned();
    state.accounts[1].snapshot.auth = AuthState::Error { message };
    screen.show(&state);
    let name = oi_core::accounts::account_names::account_name(&state.accounts[1]);
    let notice = oi_core::copy::accounts::partial_notice(&[name]);
    screen.shows(&[&notice, "Refresh"]);
}

#[gpui::test]
fn a_page_that_is_not_ported_says_so_and_the_dashboard_comes_back(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.click("Terminals");
    screen.shows(&["Terminals is not part of this preview yet. The Dashboard is."]);
    screen.hides(&[TOTAL]);
    screen.click("Dashboard");
    screen.shows(&[TOTAL]);
}

#[gpui::test]
fn the_keyboard_works_before_anything_was_clicked(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    // The first stop is the Dashboard, the second the Items.
    screen.press("tab tab");
    screen.strike("enter");
    screen.shows(&["Items is not part of this preview yet. The Dashboard is."]);
}

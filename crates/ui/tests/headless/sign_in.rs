//! Signing in with a QR code: the first account, another one, and what can go wrong on the way.
//! Only the fixture's sign-in takes part.

use crate::harness::{Answers, MAIN, Screen, Start, TRADE};
use gpui::{TestAppContext, point, px};
use oi_core::settings::tabs_config::SettingsTab;
use oi_core::storage::types::{AuthState, LoginResult};

const LOGIN: &str = "/api/accounts/login";
const CANCEL: &str = "/api/accounts/login/cancel";
const ADDED: &str = "76561198000000003";
const START: &str = "Show QR code";
const AGAIN: &str = "Show a new QR code";
const CODE: &str = "Steam sign-in QR code. Scan it with the Steam mobile app.";
const WAITING: &str = "Waiting for approval in the Steam app…";
const DIALOG: &str = "Add a Steam account";
const FAILURE: &str = "The price list is unreadable";

fn scenario(scenario: &str, cx: &mut TestAppContext) -> Screen {
    let start = Start {
        scenario,
        ..Start::default()
    };
    Screen::open(&start, cx)
}

fn dialog(scenario_name: &str, cx: &mut TestAppContext) -> Screen {
    let mut screen = scenario(scenario_name, cx);
    screen.app(|app, cx| app.open_settings(SettingsTab::Accounts, cx));
    screen.click("Add account");
    screen.shows(&[DIALOG, START]);
    screen
}

fn refresh(screen: &mut Screen) {
    let state = screen.host.state();
    screen.show(&state);
}

fn cancels(screen: &Screen) -> usize {
    screen.host.posted_to(CANCEL).len()
}

fn show_login(screen: &mut Screen, login: AuthState) {
    let mut state = screen.host.state();
    state.login = login;
    screen.show(&state);
}

/// A sign-in that ended on the server.
fn finish(screen: &mut Screen, sequence: u64, steam_id: &str, added: bool) {
    let mut state = screen.host.state();
    state.login = AuthState::SignedOut;
    state.last_login = Some(LoginResult {
        sequence,
        steam_id: steam_id.to_owned(),
        added,
    });
    screen.show(&state);
}

#[gpui::test]
fn without_an_account_there_is_only_the_sign_in(cx: &mut TestAppContext) {
    let mut screen = scenario("no-accounts", cx);
    screen.shows(&[
        "Connect your Steam account",
        "If CS2 is running on another device, OpenInventory waits until it closes. Launching CS2 later asks Steam to end OpenInventory's session.",
    ]);
    screen.hides(&["Dashboard"]);
    screen.click(START);
    assert_eq!(screen.host.posted_to(LOGIN), ["{}"]);
    refresh(&mut screen);
    screen.shows(&[CODE, WAITING]);
    screen.hides(&[START]);
    let detail = "Approve the sign-in in the Steam app…".to_owned();
    show_login(&mut screen, AuthState::Connecting { detail });
    screen.shows(&["Approve the sign-in in the Steam app…"]);
    screen.hides(&[CODE, WAITING, START]);
}

/// Each step has the focus, so the button works from the keyboard after a failure.
#[gpui::test]
fn a_code_that_ran_out_can_be_replaced(cx: &mut TestAppContext) {
    let mut screen = scenario("qr-pending", cx);
    screen.shows(&[CODE]);
    let message = "QR login timed out. Start again.".to_owned();
    show_login(&mut screen, AuthState::Error { message });
    screen.shows(&["QR login timed out. Start again.", AGAIN]);
    screen.hides(&[CODE]);
    screen.click(AGAIN);
    refresh(&mut screen);
    screen.shows(&[CODE]);
    screen.hides(&["QR login timed out. Start again."]);
}

#[gpui::test]
fn the_focus_follows_the_steps(cx: &mut TestAppContext) {
    let mut screen = scenario("no-accounts", cx);
    screen.click(START);
    refresh(&mut screen);
    let message = "Steam is down".to_owned();
    show_login(&mut screen, AuthState::Error { message });
    screen.strike("enter");
    assert_eq!(screen.host.posted_to(LOGIN).len(), 2);
}

#[gpui::test]
fn a_start_that_fails_says_why_and_is_not_asked_for_twice(cx: &mut TestAppContext) {
    let mut screen = scenario("no-accounts", cx);
    screen.host.answers.set(Answers::Held);
    screen.click(START);
    screen.click(START);
    assert_eq!(screen.host.posted_to(LOGIN).len(), 1);
    screen.host.fail_held();
    screen.settle();
    screen.shows(&[FAILURE, START]);
    screen.host.answers.set(Answers::FromServer);
    screen.click(START);
    screen.hides(&[FAILURE]);
}

#[gpui::test]
fn the_switcher_opens_the_dialog_too(cx: &mut TestAppContext) {
    let mut screen = scenario("main", cx);
    let hint = screen.at("Main · Connected").origin.y;
    screen.click_at(point(px(195.0), hint - px(14.0)));
    screen.click("Add account");
    screen.shows(&[DIALOG, START]);
    // The list is gone.
    screen.hides(&["Trade · Connected"]);
}

#[gpui::test]
fn closing_the_dialog_before_a_start_calls_nothing_off(cx: &mut TestAppContext) {
    let mut screen = dialog("main", cx);
    screen.click("Cancel");
    screen.hides(&[DIALOG]);
    assert_eq!(cancels(&screen), 0);
    // The focus is back on the button.
    screen.strike("enter");
    screen.shows(&[DIALOG]);
}

#[gpui::test]
fn a_started_sign_in_is_called_off_once(cx: &mut TestAppContext) {
    let mut screen = dialog("main", cx);
    screen.click(START);
    refresh(&mut screen);
    screen.shows(&[DIALOG, CODE]);
    screen.click("Cancel");
    screen.hides(&[DIALOG]);
    assert_eq!(cancels(&screen), 1);
    assert_eq!(screen.host.state().login, AuthState::SignedOut);

    // So is one that failed, and the escape key does the same.
    refresh(&mut screen);
    screen.click("Add account");
    let message = "Steam is down".to_owned();
    show_login(&mut screen, AuthState::Error { message });
    screen.shows(&["Steam is down", AGAIN]);
    screen.press("escape");
    screen.hides(&[DIALOG]);
    assert_eq!(cancels(&screen), 2);
}

#[gpui::test]
fn an_answer_after_the_cancel_does_nothing(cx: &mut TestAppContext) {
    let mut screen = dialog("main", cx);
    screen.host.answers.set(Answers::Held);
    screen.click(START);
    // The code is not there yet, and the server may be making it.
    screen.click("Cancel");
    assert_eq!(cancels(&screen), 1);
    screen.click("Add account");
    screen.host.fail_held();
    screen.settle();
    screen.shows(&[DIALOG, START]);
    screen.hides(&[FAILURE]);
    screen.click("Cancel");
    assert_eq!(cancels(&screen), 1);

    // Nor does a sign-in that went through all the same, not even in the next dialog.
    finish(&mut screen, 1, TRADE, false);
    screen.hides(&["Dismiss"]);
    screen.click("Add account");
    refresh(&mut screen);
    finish(&mut screen, 1, TRADE, false);
    screen.shows(&[DIALOG]);
    screen.hides(&["Dismiss"]);
}

#[gpui::test]
fn an_added_account_is_announced_and_can_be_viewed(cx: &mut TestAppContext) {
    let mut screen = dialog("add-account", cx);
    screen.click(START);
    let state = screen.settled_state();
    assert_eq!(state.accounts.len(), 3);
    screen.show(&state);
    screen.hides(&[DIALOG]);
    screen.shows(&["Added Freshly added.", "Dismiss"]);
    assert_eq!(cancels(&screen), 0);
    screen.click("View Freshly added");
    screen.hides(&["Added Freshly added."]);
    let scope = screen.app(|app, _| app.scoped_accounts()[0].account.steam_id.clone());
    assert_eq!(scope, ADDED);
}

/// The answer to the start can take longer than the sign-in itself.
#[gpui::test]
fn a_finished_sign_in_is_not_called_off(cx: &mut TestAppContext) {
    let mut screen = dialog("main", cx);
    screen.host.answers.set(Answers::Held);
    screen.click(START);
    finish(&mut screen, 1, TRADE, false);
    screen.hides(&[DIALOG]);
    screen.shows(&["Signed in to A very long Steam persona name again."]);
    assert_eq!(cancels(&screen), 0);
}

/// The account in view needs no button that leads to it.
#[gpui::test]
fn an_account_signed_in_again_has_the_page_back(cx: &mut TestAppContext) {
    let mut screen = scenario("account-error", cx);
    screen.shows(&["Parity Main isn't connected"]);
    screen.click("Sign in again");
    screen.shows(&["Sign in to Parity Main again"]);
    let mut state = screen.host.state();
    let display_name = Some("Parity Main".to_owned());
    state.accounts[0].snapshot.auth = AuthState::Ready { display_name };
    state.last_login = Some(LoginResult {
        sequence: 1,
        steam_id: MAIN.to_owned(),
        added: false,
    });
    screen.show(&state);
    let message = "Signed in to Parity Main again.";
    screen.shows(&[message]);
    screen.hides(&["Sign in to Parity Main again", "View Parity Main"]);
    // The button that opened the dialog is gone, so the focus is on the message, and what comes
    // next is the button that dismisses it.
    screen.press("tab");
    screen.strike("enter");
    screen.hides(&[message]);
}

#[gpui::test]
fn signing_in_to_the_wrong_account_is_a_warning(cx: &mut TestAppContext) {
    let mut screen = scenario("account-error", cx);
    screen.click("Sign in again");
    finish(&mut screen, 1, TRADE, false);
    screen.shows(&[
        "Signed in as A very long Steam persona name, not Parity Main. Sign in again from Parity Main's Steam app to reconnect it.",
        "View A very long Steam persona name",
    ]);
    // Trying again takes the message away.
    screen.click("Sign in again");
    screen.hides(&["Dismiss"]);
}

//! The Terminals page: what it lists, and activating one, which cannot be undone.

use crate::harness::{Answers, MAIN, NARROW, Rule, Screen, Start};
use gpui::{TestAppContext, point};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::storage::types::{AppSnapshot, AuthState};
use oi_ui::platform::{Request, RequestError};
use oi_ui::state::Route;
use std::time::Duration;

const ACTIVATE: &str = "/api/terminals/activate";
const BUTTON: &str = "Activate…";
const TITLE: &str = "Activate Sealed Genesis Terminal on Parity Main?";
const TICK: &str = "I understand this can't be undone";
const CONFIRM: &str = "Activate permanently";
const WORKING: &str = "Activating…";
const NONE: &str = "You don't own any Terminals.";
/// The one body the Sealed Genesis Terminal may ever be activated with.
const GENESIS: &str = r#"{"accountId":"76561198000000001","id":"41000000007"}"#;

/// Longer than the page waits before it fetches what a push says has changed.
const PUSH: Duration = Duration::from_secs(1);

pub fn open(cx: &mut TestAppContext) -> Screen {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.open_page(Route::Terminals);
    screen.host.posted.borrow_mut().clear();
    screen
}

/// Shows what the server says now.
pub fn catch_up(screen: &mut Screen) {
    let state = screen.host.state();
    screen.show(&state);
    screen.wait(PUSH);
}

fn click_activate(screen: &mut Screen, terminal: &str) {
    let row = screen.at(terminal).center().y;
    let column = screen.at(BUTTON).center().x;
    screen.click_at(point(column, row));
}

fn confirm_genesis(screen: &mut Screen) {
    click_activate(screen, "Sealed Genesis Terminal");
    screen.shows(&[TITLE]);
    screen.click(TICK);
    screen.click(CONFIRM);
}

fn activations(screen: &Screen) -> Vec<String> {
    let posted = screen.host.requests_to(ACTIVATE).into_iter();
    posted.map(|(_, body)| body).collect()
}

/// CS2 activates the Terminal, and the app does not know yet.
fn activate_elsewhere(screen: &Screen) {
    let request = Request {
        path: ACTIVATE.to_owned(),
        body: Some(GENESIS.to_owned()),
    };
    screen.host.carry_out(request).unwrap();
}

#[gpui::test]
fn active_ones_come_with_their_offer_and_sealed_ones_after_them(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.shows(&[
        "Terminals",
        "Account: Parity Main",
        "Activate Terminals and browse their offers. OpenInventory can't buy from them.",
        "Active",
        "Active Genesis Terminal",
        "Expires in 3d 5h (Nov 21, 2:30 PM)",
        "AWP",
        "Ice Coaled (Minimal Wear)",
        "$42.25",
        "$11.85",
        "-$30.40",
        "Next offer…",
        "Active Dead Hand Terminal",
        "Expires in less than 1 hour (Nov 18, 10:00 AM)",
        "MP9",
        "Final offer",
        "Sealed",
        "Sealed Genesis Terminal",
        "Sealed Dead Hand Terminal",
        "In a storage unit. Move it to your inventory to activate it.",
    ]);
    screen.hides(&[
        NONE,
        "Earlier offers (seen this session)".to_uppercase().as_str(),
    ]);
    let active = screen.at("Active Dead Hand Terminal").top();
    assert!(active < screen.at("Sealed Genesis Terminal").top());
}

#[gpui::test]
fn it_fits_a_phone(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.resize(NARROW);
    for words in ["Next offer…", "Final offer", BUTTON, "-$30.40"] {
        let place = screen.at(words);
        assert!(place.right() <= gpui::px(390.0 - 16.0), "{words} {place:?}");
    }
}

#[gpui::test]
fn nothing_is_sent_before_the_box_is_ticked_and_the_red_button_pressed(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    click_activate(&mut screen, "Sealed Genesis Terminal");
    screen.shows(&[
        TITLE,
        "This is permanent and can't be undone.",
        "The sealed Terminal is used up and becomes an active one with an expiry timer.",
    ]);
    screen.click(CONFIRM);
    screen.press("enter");
    screen.click(TICK);
    screen.click("Cancel");
    screen.hides(&[TITLE]);
    // The tick was for that question only.
    click_activate(&mut screen, "Sealed Genesis Terminal");
    screen.click(CONFIRM);
    screen.press("escape");
    screen.hides(&[TITLE]);
    assert_eq!(activations(&screen), [""; 0]);
}

#[gpui::test]
fn it_activates_the_terminal_it_asked_about(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    confirm_genesis(&mut screen);
    screen.hides(&[TITLE]);
    let sent = screen.host.requests_to(ACTIVATE);
    assert_eq!(sent, [(ACTIVATE.to_owned(), GENESIS.to_owned())]);
    catch_up(&mut screen);
    screen.shows(&["Expires in 7d 0h (Nov 25, 9:30 AM)"]);
    assert_eq!(activations(&screen).len(), 1);
}

#[gpui::test]
fn each_button_is_for_its_own_terminal(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    click_activate(&mut screen, "Sealed Dead Hand Terminal");
    screen.shows(&["Activate Sealed Dead Hand Terminal on Parity Main?"]);
    screen.click(TICK);
    screen.click(CONFIRM);
    let body = r#"{"accountId":"76561198000000001","id":"41000000014"}"#;
    assert_eq!(activations(&screen), [body]);
}

#[gpui::test]
fn an_impatient_user_activates_once(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.script.set(ACTIVATE, Rule::Hold);
    confirm_genesis(&mut screen);
    screen.shows(&[WORKING]);
    screen.click(WORKING);
    screen.click(WORKING);
    screen.strike("enter");
    screen.strike("space");
    // Nor is there a way to another Terminal meanwhile.
    screen.click("Cancel");
    screen.press("escape");
    click_activate(&mut screen, "Sealed Dead Hand Terminal");
    screen.shows(&[TITLE, WORKING]);
    assert_eq!(activations(&screen), [GENESIS]);
    screen.host.script.let_go(ACTIVATE, Ok("{}".to_owned()));
    screen.settle();
    screen.hides(&[TITLE, WORKING]);
    assert_eq!(activations(&screen), [GENESIS]);
}

/// The server can take a late notice for another Terminal as the confirmation of this one. The page
/// must not add to that by believing the answer over the inventory.
#[gpui::test]
fn only_the_inventory_says_that_a_terminal_is_active(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    let answer = Rule::Answer(Ok("{}".to_owned()));
    screen.host.script.set(ACTIVATE, answer);
    confirm_genesis(&mut screen);
    screen.hides(&[TITLE]);
    catch_up(&mut screen);
    let active = screen.at("Active Dead Hand Terminal").top();
    assert!(screen.at("Sealed Genesis Terminal").top() > active);
    screen.hides(&["Expires in 7d 0h (Nov 25, 9:30 AM)"]);
    click_activate(&mut screen, "Sealed Genesis Terminal");
    screen.shows(&[TITLE]);
}

#[gpui::test]
fn a_refusal_stays_until_the_user_tries_again(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    let refusal = "Steam did not confirm the activation";
    let body = format!(r#"{{"error":"{refusal}"}}"#);
    let refused = Rule::Answer(Err(RequestError::refused(504, &body)));
    screen.host.script.set(ACTIVATE, refused);
    confirm_genesis(&mut screen);
    screen.shows(&[TITLE, refusal, CONFIRM]);
    screen.wait(Duration::from_mins(5));
    assert_eq!(activations(&screen), [GENESIS]);
    screen.host.script.clear(ACTIVATE);
    screen.click(CONFIRM);
    screen.hides(&[TITLE, refusal]);
    assert_eq!(activations(&screen), [GENESIS, GENESIS]);
}

#[gpui::test]
fn a_question_goes_when_its_terminal_does(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    click_activate(&mut screen, "Sealed Genesis Terminal");
    screen.click(TICK);
    activate_elsewhere(&screen);
    catch_up(&mut screen);
    screen.hides(&[TITLE, CONFIRM]);
    screen.shows(&["Expires in 7d 0h (Nov 25, 9:30 AM)"]);
    assert_eq!(activations(&screen), [""; 0]);
}

#[gpui::test]
fn a_question_stays_when_the_list_is_read_again(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    click_activate(&mut screen, "Sealed Genesis Terminal");
    screen.click(TICK);
    let mut state = screen.host.state();
    state.accounts[0].snapshot.revision += 1;
    screen.show(&state);
    screen.wait(PUSH);
    screen.click(CONFIRM);
    assert_eq!(activations(&screen), [GENESIS]);
}

#[gpui::test]
fn a_lost_answer_says_so_and_never_activates_again_by_itself(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.script.set(ACTIVATE, Rule::LoseAnswer);
    confirm_genesis(&mut screen);
    screen.shows(&[TITLE, "The connection was lost"]);
    screen.wait(Duration::from_mins(1));
    // The inventory says that it did work, so there is nothing left to try again.
    catch_up(&mut screen);
    screen.hides(&[TITLE, CONFIRM]);
    screen.shows(&["Expires in 7d 0h (Nov 25, 9:30 AM)"]);
    assert_eq!(activations(&screen), [GENESIS]);
}

#[gpui::test]
fn a_failure_after_the_terminal_is_gone_cannot_be_tried_again(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.script.set(ACTIVATE, Rule::Hold);
    confirm_genesis(&mut screen);
    activate_elsewhere(&screen);
    catch_up(&mut screen);
    // Its outcome is still to come, so the dialog waits for it.
    screen.shows(&[TITLE, WORKING]);
    let lost = RequestError::Unreachable("The connection was lost".to_owned());
    screen.host.script.let_go(ACTIVATE, Err(lost));
    screen.settle();
    screen.shows(&[TITLE, "The connection was lost"]);
    screen.click(CONFIRM);
    assert_eq!(activations(&screen), [GENESIS]);
    screen.click("Cancel");
    screen.hides(&[TITLE]);
}

fn disconnected(screen: &Screen) -> AppSnapshot {
    let mut state = screen.host.state();
    state.accounts[0].snapshot.auth = AuthState::Error {
        message: "Steam closed the connection".to_owned(),
    };
    state
}

#[gpui::test]
fn a_question_goes_when_the_account_disconnects(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    click_activate(&mut screen, "Sealed Genesis Terminal");
    screen.click(TICK);
    let state = disconnected(&screen);
    screen.show(&state);
    screen.shows(&["Steam closed the connection"]);
    screen.hides(&[TITLE, CONFIRM, BUTTON]);
    assert_eq!(activations(&screen), [""; 0]);
}

#[gpui::test]
fn a_disconnect_during_the_activation_keeps_its_outcome(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.script.set(ACTIVATE, Rule::Hold);
    confirm_genesis(&mut screen);
    let state = disconnected(&screen);
    screen.show(&state);
    screen.shows(&[TITLE, WORKING]);
    let failed = RequestError::refused(503, r#"{"error":"Steam closed the connection"}"#);
    screen.host.script.let_go(ACTIVATE, Err(failed));
    screen.settle();
    screen.shows(&[TITLE, "Steam closed the connection"]);
    screen.click(CONFIRM);
    // Back again, the question starts from the beginning.
    screen.click("Cancel");
    catch_up(&mut screen);
    screen.hides(&[TITLE]);
    assert_eq!(activations(&screen), [GENESIS]);
}

#[gpui::test]
fn the_question_names_the_account_only_when_there_is_a_choice(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    let mut state = screen.host.state();
    state
        .accounts
        .retain(|account| account.account.steam_id == MAIN);
    screen.show(&state);
    screen.wait(PUSH);
    click_activate(&mut screen, "Sealed Genesis Terminal");
    screen.shows(&["Activate Sealed Genesis Terminal?"]);
}

#[gpui::test]
fn an_account_without_terminals_says_so(cx: &mut TestAppContext) {
    let start = Start {
        scenario: "empty",
        account: "76561198000000003",
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.open_page(Route::Terminals);
    screen.shows(&[NONE]);
    screen.hides(&["Active", "Sealed"]);
}

#[gpui::test]
fn all_accounts_have_to_choose_one(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.open_page(Route::Terminals);
    screen.shows(&["Choose an account"]);
    screen.hides(&[BUTTON, "Next offer…"]);
    assert!(screen.host.requests_to("/api/terminals/offer").is_empty());
}

#[gpui::test]
fn it_waits_and_can_try_again(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.host.answers.set(Answers::Failure);
    screen.open_page(Route::Terminals);
    screen.shows(&["Couldn't load this page", "The price list is unreadable"]);
    screen.host.answers.set(Answers::FromServer);
    screen.click("Try again");
    screen.shows(&["Sealed Genesis Terminal"]);
    screen.hides(&["Couldn't load this page"]);
}

#[gpui::test]
fn it_says_that_it_loads(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.host.answers.set(Answers::Never);
    screen.open_page(Route::Terminals);
    screen.shows(&["Loading…"]);
    screen.hides(&[NONE]);
}

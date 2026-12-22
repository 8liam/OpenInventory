//! Settings > Accounts: labels, and removing an account.

use crate::harness::{Answers, MAIN, NARROW, Screen, Start};
use gpui::{TestAppContext, point};
use oi_core::accounts::types::AccountLabel;
use oi_core::settings::tabs_config::SettingsTab;

const LABEL_SELECT: &str = "Label for Parity Main";
const LABEL_PATH: &str = "/api/accounts/label";
const REMOVE_PATH: &str = "/api/accounts/remove";
const REMOVE_TITLE: &str = "Remove Parity Main?";
const TICK: &str = "I understand this account will be signed out";
const FAILURE: &str = "The price list is unreadable";

fn open(cx: &mut TestAppContext) -> Screen {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.app(|app, cx| app.open_settings(SettingsTab::Accounts, cx));
    screen
}

/// Every row has a "Remove", so the main account's is the one beside its label.
fn ask_to_remove(screen: &mut Screen) {
    let row = screen.at(LABEL_SELECT).center().y;
    let column = screen.at("Remove").center().x;
    screen.click_at(point(column, row));
}

fn refresh(screen: &mut Screen) {
    let state = screen.host.state();
    screen.show(&state);
}

#[gpui::test]
fn a_label_is_stored_and_can_be_taken_off(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    let label = |screen: &Screen| screen.host.state().accounts[0].account.label;
    assert_eq!(label(&screen), Some(AccountLabel::Main));
    screen.click(LABEL_SELECT);
    screen.click("Alt");
    assert_eq!(label(&screen), Some(AccountLabel::Alt));
    refresh(&mut screen);
    screen.shows(&["Alt · Connected"]);
    screen.click(LABEL_SELECT);
    screen.click("No label");
    assert_eq!(label(&screen), None);
    assert_eq!(
        screen.host.posted_to(LABEL_PATH),
        [
            r#"{"accountId":"76561198000000001","label":"alt"}"#,
            r#"{"accountId":"76561198000000001","label":null}"#
        ]
    );
}

#[gpui::test]
fn a_label_that_is_being_stored_or_failed_says_so(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    screen.host.answers.set(Answers::Held);
    screen.click(LABEL_SELECT);
    screen.click("Alt");
    screen.shows(&["Saving…"]);
    // Another choice has to wait.
    screen.click(LABEL_SELECT);
    screen.click("No label");
    assert_eq!(screen.host.posted_to(LABEL_PATH).len(), 1);
    screen.host.fail_held();
    screen.settle();
    screen.hides(&["Saving…"]);
    screen.shows(&[FAILURE]);
    screen.host.answers.set(Answers::FromServer);
    screen.click(LABEL_SELECT);
    screen.click("Alt");
    screen.hides(&[FAILURE]);
}

#[gpui::test]
fn removing_an_account_needs_its_confirmation(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    ask_to_remove(&mut screen);
    screen.shows(&[REMOVE_TITLE, "This signs the account out of OpenInventory."]);
    screen.click("Remove account");
    screen.click("Cancel");
    screen.hides(&[REMOVE_TITLE]);
    assert!(screen.host.posted_to(REMOVE_PATH).is_empty());

    ask_to_remove(&mut screen);
    screen.click(TICK);
    screen.host.answers.set(Answers::Failure);
    screen.click("Remove account");
    screen.shows(&[REMOVE_TITLE, FAILURE]);
    screen.host.answers.set(Answers::FromServer);
    screen.click("Remove account");
    screen.hides(&[REMOVE_TITLE]);
    let removal = r#"{"accountId":"76561198000000001"}"#;
    assert_eq!(screen.host.posted_to(REMOVE_PATH), [removal, removal]);
    let state = screen.host.state();
    let gone = |account: &oi_core::storage::types::AccountState| account.account.steam_id != MAIN;
    assert!(state.accounts.len() == 1 && state.accounts.iter().all(gone));
    screen.show(&state);
    screen.hides(&[LABEL_SELECT, "Parity Main"]);
}

/// The button that asked is gone with its row, so the focus goes to the one that is always there.
#[gpui::test]
fn the_focus_goes_on_after_a_removal(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    ask_to_remove(&mut screen);
    screen.click(TICK);
    screen.click("Remove account");
    refresh(&mut screen);
    screen.strike("enter");
    screen.shows(&["Add a Steam account"]);
}

#[gpui::test]
fn the_controls_go_below_the_name_in_a_narrow_window(cx: &mut TestAppContext) {
    let mut screen = open(cx);
    let name = screen.at("A very long Steam persona name").center().y;
    let label = "Label for A very long Steam persona name";
    assert_eq!(screen.at(label).center().y, name);
    screen.resize(NARROW);
    let name = screen.at("A very long Steam persona name").bottom();
    assert!(screen.at(label).top() > name);
}

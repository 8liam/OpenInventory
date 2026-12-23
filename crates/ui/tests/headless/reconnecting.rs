//! What an account that is not connected shows, and trying its saved login again.

use crate::harness::{Answers, Screen, Start};
use gpui::TestAppContext;
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::settings::tabs_config::SettingsTab;
use oi_core::storage::types::AuthState;

const REJECTED: &str = "Steam rejected the saved login. Sign in again with the QR code.";
const REFUSED: &str = "Sign in again with the QR code.";
const PATH: &str = "/api/accounts/reconnect";

fn broken(account: &str, cx: &mut TestAppContext) -> Screen {
    let start = Start {
        scenario: "account-error",
        account,
        ..Start::default()
    };
    Screen::open(&start, cx)
}

#[gpui::test]
fn a_failed_reconnect_says_why_until_the_account_is_back(cx: &mut TestAppContext) {
    let mut screen = broken(crate::harness::MAIN, cx);
    screen.shows(&["Parity Main isn't connected", REJECTED]);
    screen.hides(&[REFUSED]);
    screen.host.answers.set(Answers::Held);
    screen.click("Reconnect");
    screen.shows(&["Reconnecting…"]);
    screen.click("Reconnecting…");
    assert_eq!(screen.host.posted_to(PATH).len(), 1);
    screen.host.fail_held();
    screen.settle();
    screen.host.answers.set(Answers::FromServer);
    screen.click("Reconnect");
    screen.shows(&[REFUSED]);

    let broken = screen.host.state();
    let mut state = broken.clone();
    let display_name = Some("Parity Main".to_owned());
    state.accounts[0].snapshot.auth = AuthState::Ready { display_name };
    screen.show(&state);
    screen.show(&broken);
    screen.shows(&[REJECTED]);
    screen.hides(&[REFUSED]);
}

#[gpui::test]
fn the_accounts_panel_has_the_same_buttons(cx: &mut TestAppContext) {
    let mut screen = broken(crate::harness::MAIN, cx);
    screen.app(|app, cx| app.open_settings(SettingsTab::Accounts, cx));
    screen.shows(&[REJECTED, "Needs attention"]);
    screen.click("Reconnect");
    screen.shows(&[REFUSED]);
    screen.click("Sign in again");
    screen.shows(&["Sign in to Parity Main again"]);
}

#[gpui::test]
fn a_page_of_all_accounts_offers_to_fix_the_broken_one(cx: &mut TestAppContext) {
    let mut screen = broken(ALL_ACCOUNTS, cx);
    screen.shows(&["Refresh", "Reconnect", "Sign in again"]);
    screen.click("Open settings");
    screen.shows(&["Stored on this computer."]);
}

#[gpui::test]
fn an_account_that_connects_says_how_far_it_is(cx: &mut TestAppContext) {
    let start = Start {
        scenario: "connecting",
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.shows(&["Waiting for the CS2 Game Coordinator…"]);
    screen.hides(&["Reconnect", "Refresh"]);
}

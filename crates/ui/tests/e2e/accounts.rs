//! Several accounts: adding one, removing one, and one that fails beside one that works.

use super::{ADDED, ALL_TOTAL, LOGIN, MAIN, MAIN_TOTAL, Running, TRADE, TRADE_TOTAL, World};
use gpui::{TestAppContext, point};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::copy::accounts::partial_notice;

const REMOVE: &str = "/api/accounts/remove";
const RECONNECT: &str = "/api/accounts/reconnect";
const LABEL_SELECT: &str = "Label for Parity Main";
const TICK: &str = "I understand this account will be signed out";
const DIALOG: &str = "Add a Steam account";
const ACCOUNTS: &str = "SELECT steam_id FROM accounts ORDER BY steam_id";

fn accounts_panel(account: &str, cx: &mut TestAppContext) -> Running {
    let mut app = Running::start(World::viewing("main", account), cx);
    app.click("Settings");
    app.click("Accounts");
    app
}

#[gpui::test]
fn removing_an_account_signs_it_out_of_steam_and_takes_it_off_the_disk(cx: &mut TestAppContext) {
    let mut app = accounts_panel(ALL_ACCOUNTS, cx);
    assert_eq!(app.world.saved_logins(), [MAIN, TRADE]);
    // Every row has a "Remove", so the main account's is the one beside its label.
    let row = app.at(LABEL_SELECT).center().y;
    let column = app.at("Remove").center().x;
    app.click_at(point(column, row));
    app.shows(&["Remove Parity Main?"]);
    // Not before the box is ticked.
    app.click("Remove account");
    assert_eq!(app.world.steam.log(), [""; 0]);
    app.click(TICK);
    app.click("Remove account");
    app.hides(&["Remove Parity Main?", LABEL_SELECT, "Parity Main"]);
    app.shows(&["A very long Steam persona name"]);

    let removal = format!(r#"{{"accountId":"{MAIN}"}}"#);
    assert_eq!(app.host.posted_to(REMOVE), [removal]);
    assert_eq!(app.world.steam.asked("logout"), [format!("logout {MAIN}")]);
    assert_eq!(app.world.saved_logins(), [TRADE]);
    assert_eq!(app.world.column(ACCOUNTS), [TRADE]);
    let units = "SELECT count(*) FROM unit_contents WHERE steam_id = '76561198000000001'";
    assert_eq!(app.world.column(units), ["0"]);
    app.click("Dashboard");
    app.shows(&[TRADE_TOTAL]);

    let mut app = app.restart(cx);
    app.shows(&[TRADE_TOTAL]);
    app.hides(&["Parity Main"]);
    assert_eq!(app.host.shown().unwrap().accounts.len(), 1);
    assert_eq!(app.world.steam.asked("logout").len(), 1);
}

#[gpui::test]
fn an_account_that_fails_leaves_the_other_one_working(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", ALL_ACCOUNTS), cx);
    app.shows(&[ALL_TOTAL]);
    app.world.steam.disconnect(MAIN, "Steam is down");
    app.sync();
    app.shows(&[&partial_notice(&["Parity Main"]), TRADE_TOTAL, "Reconnect"]);
    app.hides(&[ALL_TOTAL]);

    app.world
        .steam
        .refuse("reconnect", 409, "Sign in again with the QR code.");
    app.click("Reconnect");
    app.shows(&["Sign in again with the QR code.", TRADE_TOTAL]);
    app.click("Reconnect");
    app.shows(&[ALL_TOTAL]);
    app.hides(&["Sign in again with the QR code.", "Reconnect"]);
    let body = format!(r#"{{"accountId":"{MAIN}"}}"#);
    assert_eq!(app.host.posted_to(RECONNECT), [body.clone(), body]);
    let reconnect = format!("reconnect {MAIN}");
    assert_eq!(
        app.world.steam.asked("reconnect"),
        [reconnect.clone(), reconnect]
    );
}

#[gpui::test]
fn another_account_is_added_from_the_settings_and_stays(cx: &mut TestAppContext) {
    let mut app = accounts_panel(MAIN, cx);
    app.click("Add account");
    app.shows(&[DIALOG]);
    app.click("Show QR code");
    app.world.qr.approve(ADDED);
    let state = app.until(|state| state.accounts.len() == 3);
    assert_eq!(
        state.last_login.map(|login| (login.steam_id, login.added)),
        Some((ADDED.to_owned(), true))
    );
    app.hides(&[DIALOG]);
    app.shows(&["Added Freshly added.", "Label for Freshly added"]);
    assert_eq!(app.world.steam.log(), ["qr start"]);
    assert_eq!(app.host.posted_to(LOGIN), ["{}"]);
    assert_eq!(app.world.saved_logins(), [MAIN, TRADE, ADDED]);
    assert_eq!(app.world.column(ACCOUNTS), [MAIN, TRADE, ADDED]);

    let mut app = app.restart(cx);
    assert_eq!(app.host.shown().unwrap().accounts.len(), 3);
    app.hides(&["Added Freshly added."]);
    app.click("Settings");
    app.click("Accounts");
    app.shows(&["Label for Freshly added"]);
}

#[gpui::test]
fn signing_in_to_an_account_that_is_there_adds_nothing(cx: &mut TestAppContext) {
    let mut app = accounts_panel(MAIN, cx);
    app.click("Add account");
    app.click("Show QR code");
    app.world.qr.approve(TRADE);
    app.until(|state| state.last_login.is_some());
    app.hides(&[DIALOG]);
    app.shows(&["Signed in to A very long Steam persona name again."]);
    assert_eq!(app.host.shown().unwrap().accounts.len(), 2);
    assert_eq!(app.world.column(ACCOUNTS), [MAIN, TRADE]);
}

#[gpui::test]
fn a_dialog_that_is_closed_calls_the_code_off_at_steam(cx: &mut TestAppContext) {
    let mut app = accounts_panel(MAIN, cx);
    app.click("Add account");
    app.click("Show QR code");
    app.click("Cancel");
    app.hides(&[DIALOG]);
    assert_eq!(app.world.steam.log(), ["qr start", "qr cancel"]);
    // The next dialog starts without the old code.
    app.click("Add account");
    app.shows(&[DIALOG, "Show QR code"]);
}

/// The account in view with its login gone, and the dialog that signs it in again.
fn signing_in_again(cx: &mut TestAppContext) -> Running {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    app.world.steam.disconnect(MAIN, "The saved login expired");
    app.sync();
    app.shows(&["Parity Main isn't connected", "Sign in again"]);
    app.hides(&[MAIN_TOTAL]);
    app.click("Sign in again");
    app.shows(&["Sign in to Parity Main again"]);
    app.click("Show QR code");
    app
}

#[gpui::test]
fn a_broken_account_signed_in_again_has_its_page_back(cx: &mut TestAppContext) {
    let mut app = signing_in_again(cx);
    let logins = app.world.saved_logins();
    app.world.steam.mend(MAIN);
    app.world.qr.approve(MAIN);
    app.until(|state| state.last_login.is_some());
    app.hides(&[
        "Sign in to Parity Main again",
        "Parity Main isn't connected",
    ]);
    app.shows(&["Signed in to Parity Main again.", MAIN_TOTAL]);
    assert_eq!(app.world.steam.asked("qr"), ["qr start"]);
    assert_eq!(app.world.saved_logins(), logins);
    assert_eq!(app.world.column(ACCOUNTS), [MAIN, TRADE]);
}

#[gpui::test]
fn signing_in_to_another_account_instead_is_a_warning(cx: &mut TestAppContext) {
    let mut app = signing_in_again(cx);
    app.world.qr.approve(TRADE);
    app.until(|state| state.last_login.is_some());
    app.shows(&[
        "Signed in as A very long Steam persona name, not Parity Main. Sign in again from Parity Main's Steam app to reconnect it.",
        "View A very long Steam persona name",
    ]);
    app.hides(&[MAIN_TOTAL]);
    assert_eq!(app.world.column(ACCOUNTS), [MAIN, TRADE]);
}

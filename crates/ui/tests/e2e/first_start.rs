//! The first start on an empty data folder: the sign-in, the first sync, and what is on the disk
//! afterwards.

use super::world::APPROVE;
use super::{ITEM_FILES, LOGIN, MAIN, MAIN_TOTAL, Running, World};
use gpui::TestAppContext;
use oi_core::storage::config::{item_data, price_data};
use std::collections::HashSet;

const START: &str = "Show QR code";
const CODE: &str = "Steam sign-in QR code. Scan it with the Steam mobile app.";
const WAITING: &str = "Waiting for approval in the Steam app…";
const WELCOME: &str = "Connect your Steam account";

#[gpui::test]
fn a_first_start_signs_in_with_the_code_and_shows_what_the_account_is_worth(
    cx: &mut TestAppContext,
) {
    let world = World::fresh();
    assert!(!world.file("openinventory.db").exists());
    let mut app = Running::start(world, cx);
    app.shows(&[WELCOME, START]);
    app.hides(&["Dashboard", MAIN_TOTAL]);
    // The server made its database and fetched the item files, each of them once.
    assert!(app.world.file("openinventory.db").exists());
    assert_eq!(app.world.saved_logins(), [""; 0]);
    let files = app.world.web.asked(item_data::BASE_URL);
    let different: HashSet<_> = files.iter().collect();
    assert_eq!(files.len(), ITEM_FILES, "{files:?}");
    assert_eq!(different.len(), files.len(), "{files:?}");
    assert_eq!(app.world.steam.log(), [""; 0]);

    app.click(START);
    assert_eq!(app.host.posted_to(LOGIN), ["{}"]);
    assert_eq!(app.world.steam.log(), ["qr start"]);
    app.shows(&[CODE, WAITING]);
    app.hides(&[START]);

    app.world.qr.scan();
    app.sync();
    app.shows(&[APPROVE]);
    app.hides(&[CODE, WAITING]);
    assert_eq!(app.world.saved_logins(), [""; 0]);

    app.world.qr.approve(MAIN);
    let state = app.until(|state| state.last_login.is_some());
    assert_eq!(state.accounts.len(), 1);
    app.shows(&[
        "Dashboard",
        "Account: Parity Main",
        MAIN_TOTAL,
        "4/4 units",
        "106",
    ]);
    app.hides(&[WELCOME, START, APPROVE]);
    // One start was enough, and the prices came from the web.
    assert_eq!(app.host.posted_to(LOGIN).len(), 1);
    assert_eq!(app.world.steam.asked("qr"), ["qr start"]);
    assert!(!app.world.web.asked(price_data::BASE_URL).is_empty());
    assert_eq!(app.world.saved_logins(), [MAIN]);
    assert_eq!(app.world.column("SELECT steam_id FROM accounts"), [MAIN]);
}

#[gpui::test]
fn the_account_is_still_signed_in_after_a_restart(cx: &mut TestAppContext) {
    let mut app = Running::start(World::fresh(), cx);
    app.click(START);
    app.world.qr.approve(MAIN);
    app.until(|state| state.last_login.is_some());
    app.shows(&[MAIN_TOTAL]);

    let mut app = app.restart(cx);
    // One account has no chip that says whose page it is.
    app.shows(&["Parity Main", MAIN_TOTAL]);
    app.hides(&[WELCOME, START, "Account: Parity Main"]);
    // Nobody had to sign in again, and no item file was fetched a second time.
    assert_eq!(app.world.steam.asked("qr"), ["qr start"]);
    assert_eq!(app.host.posted_to(LOGIN), [""; 0]);
    let files = app.world.web.asked(item_data::BASE_URL);
    assert_eq!(files.len(), ITEM_FILES, "{files:?}");
}

#[gpui::test]
fn a_code_that_steam_cannot_make_says_so_and_the_next_one_works(cx: &mut TestAppContext) {
    let mut app = Running::start(World::fresh(), cx);
    app.world
        .steam
        .refuse("qr", 503, "Steam did not return a QR challenge");
    app.click(START);
    app.shows(&[
        "Could not start Steam QR login: Steam did not return a QR challenge",
        "Show a new QR code",
    ]);
    app.hides(&[CODE]);
    app.click("Show a new QR code");
    app.shows(&[CODE, WAITING]);
    assert_eq!(app.world.steam.asked("qr"), ["qr start", "qr start"]);
    assert_eq!(app.world.saved_logins(), [""; 0]);
}

#[gpui::test]
fn a_code_that_ran_out_adds_nobody(cx: &mut TestAppContext) {
    let mut app = Running::start(World::fresh(), cx);
    app.click(START);
    app.world.qr.fail("QR login timed out. Start again.");
    app.sync();
    app.shows(&["QR login timed out. Start again.", "Show a new QR code"]);
    app.hides(&[CODE, "Dashboard"]);
    assert_eq!(app.world.column("SELECT steam_id FROM accounts"), [""; 0]);
    assert_eq!(app.world.saved_logins(), [""; 0]);
}

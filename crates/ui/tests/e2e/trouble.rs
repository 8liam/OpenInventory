//! Steam and the web when they do not work: a lost connection, CS2 on another computer, a
//! Coordinator that does not answer, and a price list that cannot be fetched.

use super::{ALL_TOTAL, MAIN, MAIN_TOTAL, Running, TRADE, World};
use gpui::TestAppContext;
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::storage::config::{
    CS2_RUNNING_MESSAGE, GC_TIMEOUT_MESSAGE, STREAM_RECONNECT_DELAYS, price_data,
};
use std::time::Duration;

const LOST: &str = "Steam closed the connection";
const REFRESH: &str = "Refresh prices and units";

/// The next server has the address of the one that died.
#[gpui::test]
fn a_server_that_dies_is_replaced_and_the_window_carries_on(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    app.crash_server();
    app.shows(&[MAIN_TOTAL, "Retry now"]);
    app.host.until_answered();
    assert_eq!(app.host.streams_opened(), 1, "before the pause is over");
    app.wait(STREAM_RECONNECT_DELAYS[0]);
    assert_eq!(app.host.streams_opened(), 2, "after the pause");
    // Not `sync`, which waits for nothing here: the new server counts its revisions from the start,
    // so the state on screen has the higher number.
    let before = app.host.shown().map(|state| state.revision);
    let now = app.host.pass_on().map(|state| state.revision);
    assert!(
        now.is_some() && now <= before,
        "revisions {before:?}, {now:?}"
    );
    app.sync();
    app.hides(&["Retry now"]);
    app.shows(&[MAIN_TOTAL]);
}

#[gpui::test]
fn a_lost_connection_takes_the_numbers_away_until_steam_is_back(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    app.shows(&[MAIN_TOTAL]);
    app.world.steam.disconnect(MAIN, LOST);
    app.sync();
    app.shows(&["Parity Main isn't connected", LOST, "Reconnect"]);
    app.hides(&[MAIN_TOTAL]);
    assert_eq!(app.world.steam.log(), [""; 0]);

    app.click("Reconnect");
    app.shows(&[MAIN_TOTAL]);
    app.hides(&[LOST, "Reconnect"]);
    assert_eq!(app.world.steam.log(), [format!("reconnect {MAIN}")]);
}

#[gpui::test]
fn cs2_running_elsewhere_is_said_for_as_long_as_it_lasts(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    // With two accounts signed in, the message says which one it is about.
    let said = format!("Parity Main: {CS2_RUNNING_MESSAGE}");
    app.hides(&[&said]);
    let running = Some(CS2_RUNNING_MESSAGE.to_owned());
    app.world
        .steam
        .trouble(MAIN, |trouble| trouble.sync_error = running);
    app.sync();
    app.shows(&[&said, "Try again"]);
    app.world
        .steam
        .trouble(MAIN, |trouble| trouble.sync_error = None);
    app.sync();
    app.hides(&[&said]);
    app.shows(&[MAIN_TOTAL]);
}

#[gpui::test]
fn a_refresh_reaches_steam_once_for_each_account(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", ALL_ACCOUNTS), cx);
    app.click("Settings");
    app.click("Data");
    app.shows(&["Covers: all accounts"]);
    app.click(REFRESH);
    // The server answers before Steam has read the units.
    app.world.steam.until_asked(&format!("refresh {TRADE}"));
    app.world.steam.until_asked(&format!("refresh {MAIN}"));
    let mut asked = app.world.steam.log();
    asked.sort();
    assert_eq!(
        asked,
        [
            format!("refresh {MAIN} forced"),
            format!("refresh {TRADE} forced")
        ]
    );
    app.sync();
    app.hides(&["Refresh failed."]);
}

#[gpui::test]
fn a_price_list_that_cannot_be_fetched_is_an_error_that_can_be_tried_again(
    cx: &mut TestAppContext,
) {
    let world = World::viewing("main", MAIN);
    world.change_database("DELETE FROM cache WHERE key LIKE 'prices:%'");
    world.web.take_down(price_data::BASE_URL);
    let mut app = Running::start(world, cx);
    // The page tries a few times by itself first.
    app.wait(Duration::from_mins(5));
    app.shows(&["Couldn't load this page", "Try again"]);
    app.hides(&[MAIN_TOTAL]);
    assert!(!app.world.web.asked(price_data::BASE_URL).is_empty());

    app.world.web.bring_back();
    app.click("Try again");
    app.shows(&[MAIN_TOTAL]);
    app.hides(&["Couldn't load this page"]);
}

#[gpui::test]
fn a_coordinator_that_does_not_answer_fails_the_terminal_and_nothing_else(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", ALL_ACCOUNTS), cx);
    app.shows(&[ALL_TOTAL]);
    app.click("Terminals");
    app.shows(&["Choose an account"]);
    app.world.steam.refuse("offer", 504, GC_TIMEOUT_MESSAGE);
    app.click("Parity Main");
    app.shows(&[
        GC_TIMEOUT_MESSAGE,
        "Active Genesis Terminal",
        "Active Dead Hand Terminal",
    ]);
    // The other Terminal has its offer: one of the two is on screen, not both.
    let offers = [app.find("Ice Coaled (Minimal Wear)"), app.find("MP9")];
    assert_eq!(offers.iter().flatten().count(), 1, "{offers:?}");
    let mut asked = app.world.steam.asked("offer");
    asked.sort();
    assert_eq!(
        asked,
        [
            format!("offer {MAIN} 41000000021"),
            format!("offer {MAIN} 41000000028")
        ]
    );
}

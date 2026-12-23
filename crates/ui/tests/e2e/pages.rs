//! What the pages say and keep, with the server and the disk behind them: the export, units that
//! still load, the account in view, the live connection and the settings of items.

use super::{ALL_TOTAL, MAIN, MAIN_TOTAL, Running, TRADE_TOTAL, World};
use gpui::{Pixels, Point, TestAppContext, point, px};
use oi_core::accounts::config::{ALL_ACCOUNTS, SELECTED_ACCOUNT_STORAGE_KEY};
use oi_core::items::view_mode::VIEW_MODE_STORAGE_KEY;
use oi_core::settings::config::SETTINGS_STORAGE_KEY;
use oi_core::storage::config::CS2_RUNNING_MESSAGE;
use oi_core::storage::config::storage_api::REFRESH;
use std::time::Duration;

const EVERYONE: &str = "2 accounts · All connected";
const RECONNECTING: &str = "Lost the live connection to the local server. Reconnecting… Showing data from Nov 18, 9:30 AM (just now).";

/// The button beside the name in the sidebar, which opens the list of accounts.
fn switcher(app: &mut Running) -> Point<Pixels> {
    let name = app.at(EVERYONE);
    point(px(195.0), name.origin.y - px(14.0))
}

/// An amount of money on screen, in cents.
fn cents(amount: &str) -> u64 {
    let digits: String = amount.chars().filter(char::is_ascii_digit).collect();
    digits.parse().unwrap()
}

#[gpui::test]
fn the_exported_history_is_the_one_in_the_database(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    app.click("CSV");
    app.click("JSON");
    let saved = app.host.saved.borrow();
    let names: Vec<_> = saved.iter().map(|download| &*download.name).collect();
    assert_eq!(
        names,
        [
            "openinventory-value-history-2026-11-18.csv",
            "openinventory-value-history-2026-11-18.json",
        ]
    );
    let rows: Vec<serde_json::Value> = serde_json::from_str(&saved[1].content).unwrap();
    // One line is the header.
    let lines = saved[0].content.trim_end().lines().count() - 1;
    assert_eq!(lines, rows.len());
    let kept = format!(
        "SELECT count(*) FROM value_snapshots WHERE steam_id = '{MAIN}' AND currency = 'USD:buff163'"
    );
    let kept: usize = app.world.column(&kept)[0].parse().unwrap();
    // The value of this moment may come on top of what is kept.
    assert!(lines > 100 && lines <= kept + 1, "{lines} of {kept}");
    assert!(saved[1].content.contains("244190.08"));
}

#[gpui::test]
fn units_that_still_load_are_counted_and_keep_a_refresh_from_steam(cx: &mut TestAppContext) {
    let mut app = Running::start(World::acting("loading-units", MAIN), cx);
    app.shows(&["1/4 units", "Loading storage units…"]);
    app.click("Refresh");
    assert_eq!(app.host.posted_to(REFRESH), [""; 0]);
    assert_eq!(app.world.steam.asked("refresh"), [""; 0]);
}

#[gpui::test]
fn all_accounts_are_worth_what_each_one_is_worth(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", ALL_ACCOUNTS), cx);
    app.shows(&[ALL_TOTAL, "5/5 units", "All accounts", EVERYONE]);
    app.hides(&["Account: Parity Main"]);
    let button = switcher(&mut app);
    app.click_at(button);
    app.click("Parity Main");
    app.shows(&[MAIN_TOTAL, "Account: Parity Main"]);
    app.hides(&[ALL_TOTAL]);
    app.click_at(button);
    app.click("A very long Steam persona name");
    app.shows(&[TRADE_TOTAL]);
    app.hides(&[MAIN_TOTAL, ALL_TOTAL]);
    assert_eq!(cents(MAIN_TOTAL) + cents(TRADE_TOTAL), cents(ALL_TOTAL));
}

#[gpui::test]
fn an_account_chosen_from_the_keyboard_is_stored_and_in_view_after_a_restart(
    cx: &mut TestAppContext,
) {
    let mut app = Running::start(World::viewing("main", ALL_ACCOUNTS), cx);
    let button = switcher(&mut app);
    app.click_at(button);
    app.press("escape");
    app.hides(&["Add account"]);
    app.shows(&[ALL_TOTAL]);
    app.click_at(button);
    app.press("down enter");
    app.sync();
    app.hides(&["Add account", ALL_TOTAL]);
    app.shows(&[MAIN_TOTAL]);
    assert_eq!(app.world.choices()[SELECTED_ACCOUNT_STORAGE_KEY], MAIN);

    let mut app = app.restart(cx);
    app.shows(&[MAIN_TOTAL, "Account: Parity Main"]);
    app.hides(&[ALL_TOTAL]);
}

/// What Steam did while the connection was away is on screen once it is back.
#[gpui::test]
fn a_dropped_live_connection_keeps_the_numbers_and_comes_back_up_to_date(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    app.hides(&["Retry now"]);
    app.host.drop_stream();
    app.settle();
    app.shows(&[MAIN_TOTAL, RECONNECTING, "Retry now"]);
    assert_eq!(app.host.streams_opened(), 1);

    let running = Some(CS2_RUNNING_MESSAGE.to_owned());
    app.world
        .steam
        .trouble(MAIN, |trouble| trouble.sync_error = running);
    app.settle();
    let said = format!("Parity Main: {CS2_RUNNING_MESSAGE}");
    app.hides(&[&said]);
    app.wait(Duration::from_mins(1));
    assert_eq!(app.host.streams_opened(), 2);
    app.sync();
    app.shows(&[&said, MAIN_TOTAL]);
    app.hides(&["Retry now", RECONNECTING]);
}

#[gpui::test]
fn the_settings_of_items_are_on_the_disk_and_chosen_after_a_restart(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    app.click("Settings");
    app.click("Items");
    app.click("Cards");
    app.click("Off");
    app.click("Default card sort");
    app.click("Name: A to Z");
    app.hides(&["Name: Z to A"]);
    let choices = app.world.choices();
    assert!(
        choices[VIEW_MODE_STORAGE_KEY].contains("grid"),
        "{choices:?}"
    );
    let settings = &choices[SETTINGS_STORAGE_KEY];
    assert!(
        settings.contains(r#""defaultSort":"name-asc","floatThreshold":"off""#),
        "{settings}"
    );

    let mut app = app.restart(cx);
    app.click("Settings");
    app.click("Items");
    app.shows(&["Name: A to Z"]);
    assert_eq!(app.world.choices(), choices);
}

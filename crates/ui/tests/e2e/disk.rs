//! Data files that are damaged or half written when the app starts.

use super::world::{CHOICES, DATABASE};
use super::{MAIN, MAIN_TOTAL, NO_HISTORY, Running, TRADE, TRADE_TOTAL, World};
use gpui::TestAppContext;
use oi_core::accounts::config::SELECTED_ACCOUNT_STORAGE_KEY;
use oi_core::settings::config::SETTINGS_STORAGE_KEY;
use oi_server::fixture::CLOCK_MS;

#[gpui::test]
fn a_half_written_login_leaves_the_other_account_working(cx: &mut TestAppContext) {
    let world = World::viewing("main", TRADE);
    let login = world.file("sessions").join(format!("{MAIN}.json"));
    let whole = std::fs::read_to_string(&login).unwrap();
    let half = &whole[..whole.len() / 2];
    std::fs::write(&login, half).unwrap();

    let mut app = Running::start(world, cx);
    app.shows(&["A very long Steam persona name", TRADE_TOTAL]);
    app.hides(&["Parity Main"]);
    let state = app.host.shown().unwrap();
    let signed_in: Vec<_> = state
        .accounts
        .iter()
        .map(|account| &account.account.steam_id)
        .collect();
    assert_eq!(signed_in, [TRADE]);
    // The file is left as it was found, for whoever wants to look at it.
    assert_eq!(std::fs::read_to_string(&login).unwrap(), half);
    assert_eq!(app.world.steam.log(), [""; 0]);
}

#[gpui::test]
fn damaged_choices_start_from_the_defaults_and_are_stored_again(cx: &mut TestAppContext) {
    let world = World::with_data("single-account");
    std::fs::write(
        world.file(CHOICES),
        r#"{"openinventory-settings": "{\"curr"#,
    )
    .unwrap();
    let mut app = Running::start(world, cx);
    app.shows(&["Parity Main", MAIN_TOTAL]);
    app.click("Settings");
    app.click("Dark");
    let choices = app.world.choices();
    assert!(
        choices[SETTINGS_STORAGE_KEY].contains(r#""colorScheme":"dark""#),
        "{choices:?}"
    );
    assert!(
        !choices.contains_key(SELECTED_ACCOUNT_STORAGE_KEY),
        "{choices:?}"
    );
}

#[gpui::test]
fn a_damaged_database_is_set_aside_and_the_accounts_are_still_signed_in(cx: &mut TestAppContext) {
    let world = World::viewing("main", MAIN);
    let damaged = b"SQLite format 3\0 and then something else entirely".repeat(64);
    std::fs::write(world.file(DATABASE), &damaged).unwrap();

    let mut app = Running::start(world, cx);
    app.shows(&["Account: Parity Main", MAIN_TOTAL]);
    // The value history was in the old file. The new one starts with what the account is worth
    // now, written down when the dashboard was first asked for.
    app.hides(&["Nov 23, 2025"]);
    app.shows(&[NO_HISTORY]);
    let kept = "SELECT steam_id || ' ' || currency || ' ' || taken_at || ' ' || round(total_value, 2) FROM value_snapshots";
    let now = format!("{MAIN} USD:buff163 {CLOCK_MS} 244190.08");
    assert_eq!(app.world.column(kept), [now]);
    let accounts = "SELECT steam_id FROM accounts ORDER BY steam_id";
    assert_eq!(app.world.column(accounts), [MAIN, TRADE]);
    assert_eq!(app.world.saved_logins(), [MAIN, TRADE]);
    let aside = app
        .world
        .file("openinventory.db.corrupt-2026-11-18T09-30-00-000Z");
    assert_eq!(std::fs::read(aside).unwrap(), damaged);
}

#[gpui::test]
fn a_database_that_is_not_one_at_all_is_set_aside_too(cx: &mut TestAppContext) {
    let world = World::viewing("single-account", MAIN);
    std::fs::write(world.file(DATABASE), "half a file").unwrap();
    let mut app = Running::start(world, cx);
    app.shows(&[MAIN_TOTAL]);
    let aside = app
        .world
        .file("openinventory.db.corrupt-2026-11-18T09-30-00-000Z");
    assert_eq!(std::fs::read_to_string(aside).unwrap(), "half a file");
}

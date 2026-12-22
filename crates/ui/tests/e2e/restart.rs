//! What the user chose and what the app collected are on the disk, and a new start finds them.

use super::{MAIN, MAIN_TOTAL, NO_HISTORY, Running, World};
use gpui::{TestAppContext, point, px};
use oi_core::accounts::config::{ALL_ACCOUNTS, SELECTED_ACCOUNT_STORAGE_KEY};
use oi_core::settings::config::SETTINGS_STORAGE_KEY;
use oi_server::fixture::CLOCK_MS;

const CSFLOAT: &str = "Prices updated just now from CSFloat";
const KEPT: [&str; 5] = [
    "SELECT count(*) FROM value_snapshots",
    "SELECT count(*) FROM history_events",
    "SELECT count(*) FROM history_sync",
    "SELECT count(*) FROM item_notes",
    "SELECT count(*) FROM watchlist",
];

fn rows(world: &World) -> Vec<String> {
    let counts = KEPT.iter().flat_map(|query| world.column(query));
    counts.collect()
}

#[gpui::test]
fn the_account_the_prices_the_label_and_the_history_survive_a_restart(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", ALL_ACCOUNTS), cx);
    let before = rows(&app.world);
    assert_ne!(before[0], "0", "the fixture has a value history");
    assert_ne!(before[1], "0", "the fixture has a case history");

    // The button beside the name in the sidebar opens the list of accounts.
    let name = app.at("2 accounts · All connected");
    app.click_at(point(px(195.0), name.origin.y - px(14.0)));
    app.click("Parity Main");
    app.shows(&["Account: Parity Main", MAIN_TOTAL, "Nov 23, 2025"]);

    app.click("Settings");
    app.click("Pricing");
    app.click("Display currency");
    // The list is longer than its box and opens at the chosen one, so EUR is out of sight.
    app.type_text("eur");
    app.press("enter");
    app.click("Default marketplace");
    app.click("CSFloat");
    app.click("Accounts");
    app.click("Label for Parity Main");
    app.click("Alt");
    app.click("Dashboard");
    // The value history is kept for each currency and marketplace, as in the TypeScript server.
    // These prices have none yet, and the first look at them writes down their first value.
    app.shows(&[CSFLOAT, "Alt · Connected", NO_HISTORY]);
    app.hides(&[MAIN_TOTAL, "Nov 23, 2025"]);
    let others =
        "SELECT steam_id || ' ' || currency FROM value_snapshots WHERE currency LIKE 'EUR%'";
    assert_eq!(app.world.column(others), [format!("{MAIN} EUR:csfloat")]);
    let kept = rows(&app.world);
    let history: usize = before[0].parse().unwrap();
    assert_eq!(kept[0], (history + 1).to_string());
    assert_eq!(kept[1..], before[1..]);

    let choices = app.world.choices();
    assert_eq!(choices[SELECTED_ACCOUNT_STORAGE_KEY], MAIN);
    let settings = &choices[SETTINGS_STORAGE_KEY];
    assert!(
        settings.contains(r#""currency":"EUR","marketplace":"csfloat""#),
        "{settings}"
    );
    let labels = "SELECT label FROM accounts ORDER BY steam_id";
    assert_eq!(app.world.column(labels), ["alt", "trade"]);

    let mut app = app.restart(cx);
    app.shows(&[
        "Account: Parity Main",
        CSFLOAT,
        "Alt · Connected",
        NO_HISTORY,
    ]);
    app.hides(&[MAIN_TOTAL, "2 accounts · All connected"]);
    assert_eq!(app.world.column(labels), ["alt", "trade"]);
    assert_eq!(rows(&app.world), kept);
    assert_eq!(app.world.choices(), choices);
    // The dashboard was asked about this account in these prices, and about nothing else.
    let asked = app.host.requests.borrow();
    let dashboards = asked
        .iter()
        .filter(|request| request.path.starts_with("/api/dashboard"));
    let dashboards: Vec<_> = dashboards.map(|request| request.path.as_str()).collect();
    // The prices come first and the account after them, as in the React app.
    let expected = format!("/api/dashboard?currency=EUR&marketplace=csfloat&account={MAIN}");
    assert_eq!(dashboards, [expected]);
}

#[gpui::test]
fn two_restarts_in_a_row_change_nothing_on_the_disk(cx: &mut TestAppContext) {
    let app = Running::start(World::viewing("main", MAIN), cx);
    let world = app.quit();
    let (logins, accounts) = (
        world.saved_logins(),
        world.column("SELECT steam_id FROM accounts"),
    );
    let before = rows(&world);
    let mut app = Running::start(world, cx).restart(cx);
    app.shows(&[MAIN_TOTAL]);
    assert_eq!(app.world.saved_logins(), logins);
    assert_eq!(app.world.column("SELECT steam_id FROM accounts"), accounts);
    assert_eq!(rows(&app.world), before);
    // Starting up asks Steam for nothing that costs anything.
    assert_eq!(app.world.steam.log(), [""; 0]);
}

const MINUTE_MS: i64 = 60_000;
const OWN: &str =
    "FROM value_snapshots WHERE steam_id = '76561198000000001' AND currency = 'USD:buff163'";

/// The app on a history whose newest value was written `minutes` ago. Gives the values of the
/// last hour or so before and after a look at the dashboard.
fn values_around_a_look(minutes: i64, cx: &mut TestAppContext) -> (Vec<String>, Vec<String>) {
    let world = World::viewing("single-account", MAIN);
    let newest: i64 = world.column(&format!("SELECT max(taken_at) {OWN}"))[0]
        .parse()
        .unwrap();
    let shift = CLOCK_MS - minutes * MINUTE_MS - newest;
    world.change_database(&format!(
        "UPDATE value_snapshots SET taken_at = taken_at + {shift}"
    ));
    let since = CLOCK_MS - 62 * MINUTE_MS;
    let recent = format!("SELECT {CLOCK_MS} - taken_at {OWN} AND taken_at > {since} ORDER BY 1");
    let before = world.column(&recent);
    let mut app = Running::start(world, cx);
    app.shows(&[MAIN_TOTAL]);
    (before, app.world.column(&recent))
}

/// One value an hour: a look at the dashboard writes the next one once the last is an hour old.
#[gpui::test]
fn a_value_an_hour_old_is_followed_by_a_new_one(cx: &mut TestAppContext) {
    let (before, after) = values_around_a_look(61, cx);
    let old = (61 * MINUTE_MS).to_string();
    assert_eq!(before, [old.as_str()]);
    assert_eq!(after, ["0", old.as_str()]);
}

#[gpui::test]
fn a_value_less_than_an_hour_old_is_not_written_again(cx: &mut TestAppContext) {
    let (before, after) = values_around_a_look(59, cx);
    assert_eq!(before, [(59 * MINUTE_MS).to_string()]);
    assert_eq!(after, before);
}

//! The watchlist: what is added and removed is in the database, and there after a restart.

use super::{MAIN, Running, World};
use gpui::TestAppContext;
use oi_server::fixture::CLOCK_MS;
use std::time::Duration;

const ADD: &str = "/api/watchlist/add";
const REMOVE: &str = "/api/watchlist/remove";
const FIELD: &str = "Search market items";
const REDLINE: &str = "Redline (Field-Tested)";
const REMOVE_REDLINE: &str = "Remove AK-47 | Redline (Field-Tested) from the watchlist";
const ADD_KARAMBIT: &str = "Add ★ Karambit to the watchlist";
const KARAMBIT_ADDED: &str = "★ Karambit is on the watchlist";
const WATCHED: &str = "SELECT market_hash_name FROM watchlist ORDER BY market_hash_name";
/// A search waits for typing to pause.
const PAUSE: Duration = Duration::from_millis(250);
/// The list is fetched again a moment after what changed it.
const REFETCH: Duration = Duration::from_millis(600);

#[gpui::test]
fn what_is_added_and_removed_is_in_the_database_and_there_after_a_restart(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    app.click("Watchlist");
    app.shows(&["8 rows", REDLINE]);
    let before = app.world.column(WATCHED);
    assert_eq!(before.len(), 8);

    app.click(REMOVE_REDLINE);
    app.wait(REFETCH);
    app.hides(&[REDLINE]);
    app.shows(&["7 rows"]);
    let body = r#"{"marketHashName":"AK-47 | Redline (Field-Tested)"}"#;
    assert_eq!(app.host.posted_to(REMOVE), [body]);

    app.click(FIELD);
    app.type_text("karambit");
    app.wait(PAUSE);
    app.click(ADD_KARAMBIT);
    app.wait(REFETCH);
    app.shows(&[KARAMBIT_ADDED, "8 rows"]);
    let body = r#"{"marketHashName":"★ Karambit","currency":"USD","marketplace":"buff163"}"#;
    assert_eq!(app.host.posted_to(ADD), [body]);

    let mut expected: Vec<_> = before
        .into_iter()
        .filter(|name| !name.contains("Redline"))
        .collect();
    expected.push("★ Karambit".to_owned());
    expected.sort();
    assert_eq!(app.world.column(WATCHED), expected);
    // The price it had when it was added is kept with the prices it was in.
    let added = "SELECT added_currency || ' ' || added_marketplace || ' ' || added_at || ' ' || added_price FROM watchlist WHERE market_hash_name = '★ Karambit'";
    assert_eq!(
        app.world.column(added),
        [format!("USD buff163 {CLOCK_MS} 847.73")]
    );

    let mut app = app.restart(cx);
    app.click("Watchlist");
    app.shows(&["8 rows", "$847.73"]);
    app.hides(&[REDLINE]);
    assert_eq!(app.world.column(WATCHED), expected);
    // Steam has no part in any of it.
    assert_eq!(app.world.steam.log(), [""; 0]);
}

/// The change since an item was added shows only in the prices it was added in.
#[gpui::test]
fn in_other_prices_the_list_is_asked_for_again_and_nothing_is_written(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    app.click("Watchlist");
    app.shows(&["8 rows", "$94.27", "+20%"]);
    let before = app
        .world
        .column("SELECT market_hash_name || added_price FROM watchlist");
    app.click("Settings");
    app.click("Pricing");
    app.click("Display currency");
    app.type_text("eur");
    app.press("enter");
    app.click("Default marketplace");
    app.click("CSFloat");
    app.click("Watchlist");
    app.shows(&["8 rows", "€84.37", "-16.67%"]);
    app.hides(&["$94.27", "+20%"]);
    let after = app
        .world
        .column("SELECT market_hash_name || added_price FROM watchlist");
    assert_eq!(after, before);
    assert_eq!(app.host.posted_to(ADD), [""; 0]);
    assert_eq!(app.host.posted_to(REMOVE), [""; 0]);
}

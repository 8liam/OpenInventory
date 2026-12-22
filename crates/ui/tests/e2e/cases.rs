//! Reading the case history from Steam, asked for on the Cases page.
//!
//! The made-up Steam has no Steam Community, so a sync here ends with that said. A sync that reads
//! pages is in `wire.rs`, where the real gateway makes the cookies.

use super::{MAIN, Running, World};
use gpui::TestAppContext;
use oi_core::storage::config::storage_api::CASES_SYNC;
use std::time::Duration;

pub const BUTTON: &str = "Sync history";
const BUSY: &str = "Syncing";
const SYNCED: &str = "Last synced 11/18/2026, 9:25:00 AM";
const NO_COMMUNITY: &str = "Steam Community is not in the fixture";
/// Between two looks at a running sync, with the moment a refetch waits.
const POLL: Duration = Duration::from_millis(3200);
/// More looks than a sync that ends needs.
const LOOKS: usize = 100;

/// Looks again as the page does while a sync runs, until none runs.
#[track_caller]
pub fn follow(app: &mut Running) {
    for _ in 0..LOOKS {
        if app.find(BUSY).is_none() {
            return;
        }
        app.wait(POLL);
    }
    app.hides(&[BUSY]);
}

#[gpui::test]
fn a_sync_is_asked_for_once_followed_and_its_failure_said(cx: &mut TestAppContext) {
    let mut app = Running::start(World::viewing("main", MAIN), cx);
    app.click("Cases");
    app.shows(&[SYNCED, BUTTON, "CASES OPENED"]);
    // A history read a moment ago is not read again by looking at it.
    assert_eq!(app.world.steam.asked("cookies"), [""; 0]);

    app.world.steam.hold("cookies");
    app.click(BUTTON);
    app.world.steam.until_asked("cookies");
    app.wait(POLL);
    app.shows(&["Syncing… 0 pages read · 0 new events", BUSY, "CASES OPENED"]);
    app.hides(&[BUTTON, SYNCED]);
    // Pressing again while it runs starts nothing.
    app.click(BUSY);
    app.strike("enter");
    let body = format!(r#"{{"accountId":"{MAIN}"}}"#);
    assert_eq!(app.host.posted_to(CASES_SYNC), [body]);

    app.world.steam.let_go("cookies");
    follow(&mut app);
    // The figures stay, and so does the way to try again.
    app.shows(&[NO_COMMUNITY, BUTTON, "CASES OPENED"]);
    assert_eq!(
        app.world.steam.asked("cookies"),
        [format!("cookies {MAIN}")]
    );

    app.click(BUTTON);
    follow(&mut app);
    app.shows(&[NO_COMMUNITY, BUTTON]);
    assert_eq!(app.world.steam.asked("cookies").len(), 2);
    assert_eq!(app.host.posted_to(CASES_SYNC).len(), 2);
}

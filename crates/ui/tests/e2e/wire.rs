//! The real gateway under the server and the window, against a Steam and a Game Coordinator that
//! answer in the wire format. Only what costs items when it goes wrong is tested at this level,
//! and every such request is read back from the Coordinator.
//!
//! Time is real here, so a request Steam never answers takes the gateway's fifteen seconds.

use super::cases::{BUTTON as SYNC_BUTTON, follow};
use super::{Running, World};
use crate::goldens::RECORDED;
use crate::items::{Item, loose, stored, terminal, unit};
use gpui::TestAppContext;
use oi_core::storage::config::storage_api::CASES_SYNC;
use oi_core::storage::types::{AppSnapshot, AuthState};

const ACTIVATE: &str = "/api/terminals/activate";
const NEXT_OFFER: &str = "/api/terminals/next-offer";
const GENESIS: u32 = 5176;
const SEALED: u64 = 41_000_000_007;
const ACTIVE: u64 = 41_000_000_021;
const OFFERED: u64 = 41_000_000_500;
const PLAY_SKINS: u64 = 40_000_000_001;
const CASES: u64 = 40_000_000_002;

const BUTTON: &str = "Activate… 41000000007";
const TITLE: &str = "Activate Sealed Genesis Terminal?";
const TICK: &str = "I understand this can't be undone";
const CONFIRM: &str = "Activate permanently";
const UNCONFIRMED: &str = "Steam didn't confirm the activation";
const NEXT: &str = "Next offer…";
const NEXT_TICK: &str = "I understand I can't go back";
const NEXT_CONFIRM: &str = "Show next offer";
const NO_OFFER: &str = "Steam didn't send the offer";
const PENDING: &str = "Steam hasn't answered the last request for an offer yet, so nothing was sent. Try again in a minute.";
const HISTORY: &str = "https://steamcommunity.com/profiles/";
/// A page of the inventory history with nothing on it and none after it.
const LAST_PAGE: &str = r#"{"success":true,"html":"","descriptions":{}}"#;

fn sealed() -> Item {
    Item {
        def_index: GENESIS,
        ..terminal(SEALED)
    }
}

/// An active Terminal with an offer on the table and more to come.
fn offering() -> [Item; 2] {
    let active = Item {
        def_index: GENESIS,
        expires: Some(1_800_000_000),
        points: Some(2),
        ..terminal(ACTIVE)
    };
    [active, stored(OFFERED, ACTIVE)]
}

pub fn is_synced(state: &AppSnapshot) -> bool {
    state.accounts.iter().all(|account| {
        let snapshot = &account.snapshot;
        let loaded = snapshot.units.iter().all(|unit| unit.loaded);
        matches!(snapshot.auth, AuthState::Ready { .. }) && loaded && !snapshot.loading_units
    })
}

/// The app with the account connected and its units read.
pub fn start(items: Vec<Item>, cx: &mut TestAppContext) -> Running {
    let mut app = Running::start(World::wired(items), cx);
    app.until(is_synced);
    app
}

#[gpui::test]
fn the_account_logs_on_once_and_each_unit_is_read_once(cx: &mut TestAppContext) {
    let items = vec![
        unit(PLAY_SKINS, "Play skins"),
        unit(CASES, "Cases"),
        stored(41_000_000_600, PLAY_SKINS),
        stored(41_000_000_601, PLAY_SKINS),
        stored(41_000_000_602, CASES),
        loose(41_000_000_700),
    ];
    let mut app = start(items, cx);
    let state = app.host.shown().unwrap();
    assert_eq!(state.accounts.len(), 1);
    assert_eq!(state.accounts[0].account.steam_id, RECORDED.steam_id);
    let units = state.accounts[0].snapshot.units.iter();
    let counts: Vec<_> = units
        .map(|unit| (unit.name.as_str(), unit.item_count))
        .collect();
    assert_eq!(counts, [("Play skins", 2), ("Cases", 1)]);
    app.shows(&["Dashboard", "2/2 units"]);

    let wire = app.world.wire();
    assert_eq!(wire.asked("logon").len(), 1);
    let mut loads = wire.asked("load");
    loads.sort();
    assert_eq!(
        loads,
        [format!("load {PLAY_SKINS}"), format!("load {CASES}")]
    );
    assert_eq!(wire.spent(), [""; 0]);
    // What was read is in the database, for the next start.
    let stored = "SELECT unit_id || ':' || item_count FROM unit_contents ORDER BY unit_id";
    let expected = [format!("{PLAY_SKINS}:2"), format!("{CASES}:1")];
    assert_eq!(app.world.column(stored), expected);
}

#[gpui::test]
fn an_activation_reaches_the_coordinator_once(cx: &mut TestAppContext) {
    let mut app = start(vec![sealed()], cx);
    app.click("Terminals");
    app.shows(&[BUTTON]);
    assert_eq!(app.world.wire().spent(), [""; 0]);
    app.click(BUTTON);
    app.shows(&[TITLE]);
    app.click(TICK);
    app.click_only(CONFIRM);
    app.settle();
    // Steam's confirmation was taken as one: nothing is said to have failed while the inventory
    // is still on its way.
    app.hides(&[UNCONFIRMED]);
    app.sync();
    app.hides(&[TITLE, BUTTON]);
    let spent = app.world.wire().spent();
    assert_eq!(
        spent.first(),
        Some(&format!("activate {SEALED}")),
        "{spent:?}"
    );
    let activations = app.world.wire().asked("activate");
    assert_eq!(activations.len(), 1, "{spent:?}");
    // The page asks a fresh Terminal for its first offer, once.
    assert!(app.world.wire().asked("next offer").len() <= 1, "{spent:?}");
    assert_eq!(app.host.posted_to(ACTIVATE).len(), 1);
}

/// The connection to Steam goes while the Coordinator has the request and has not answered.
#[gpui::test]
fn an_activation_cut_short_by_a_lost_connection_is_not_sent_again(cx: &mut TestAppContext) {
    let mut app = start(vec![sealed()], cx);
    app.click("Terminals");
    app.world.wire().gc().rules(|rules| rules.activates = false);
    app.host.defer(ACTIVATE);
    app.click(BUTTON);
    app.click(TICK);
    app.click_only(CONFIRM);
    app.world.wire().until_asked("activate");
    app.world.wire().gc().hang_up();
    app.finish(ACTIVATE);
    app.shows(&[TITLE, UNCONFIRMED]);

    // The account logs on again by itself, and the Terminal is still sealed.
    app.world.wire().until_asked_times("logon", 2);
    app.until(is_synced);
    app.click("Cancel");
    app.shows(&[BUTTON]);
    let wire = app.world.wire();
    assert_eq!(wire.asked("logon").len(), 2);
    assert_eq!(wire.spent(), [format!("activate {SEALED}")]);
    assert_eq!(app.host.posted_to(ACTIVATE).len(), 1);
}

#[gpui::test]
fn the_next_offer_reaches_the_coordinator_once(cx: &mut TestAppContext) {
    let mut app = start(offering().to_vec(), cx);
    app.click("Terminals");
    app.shows(&[NEXT]);
    assert_eq!(
        app.world.wire().asked("show offer"),
        [format!("show offer {ACTIVE} at 2")]
    );
    assert_eq!(app.world.wire().spent(), [""; 0]);
    app.click(NEXT);
    app.click(NEXT_TICK);
    app.click(NEXT_CONFIRM);
    app.hides(&[NEXT_CONFIRM]);
    assert_eq!(
        app.world.wire().spent(),
        [format!("next offer {ACTIVE} at 2")]
    );
    let posted = app.host.posted_to(NEXT_OFFER);
    let seen = format!(r#""offerId":"{OFFERED}""#);
    assert_eq!(posted.len(), 1);
    assert!(posted[0].contains(&seen), "{posted:?}");
}

/// The Coordinator says nothing, so the gateway gives up after its fifteen seconds. Steam may
/// still act on that request, so a second press sends nothing: it would skip an offer nobody saw.
#[gpui::test]
fn a_next_offer_that_times_out_is_not_asked_for_a_second_time(cx: &mut TestAppContext) {
    let mut app = start(offering().to_vec(), cx);
    app.click("Terminals");
    app.shows(&[NEXT]);
    app.world.wire().gc().rules(|rules| rules.offers = false);
    app.click(NEXT);
    app.click(NEXT_TICK);
    app.click(NEXT_CONFIRM);
    app.shows(&[NEXT_CONFIRM, NO_OFFER]);
    let asked = format!("next offer {ACTIVE} at 2");
    assert_eq!(app.world.wire().spent(), [asked.as_str()]);

    app.world.wire().gc().rules(|rules| rules.offers = true);
    app.click(NEXT_CONFIRM);
    app.shows(&[NEXT_CONFIRM, PENDING]);
    assert_eq!(app.world.wire().spent(), [asked.as_str()]);
    // Both requests named the offer on the table.
    let posted = app.host.posted_to(NEXT_OFFER);
    let seen = format!(r#""offerId":"{OFFERED}""#);
    assert_eq!(posted.len(), 2);
    assert!(posted.iter().all(|body| body.contains(&seen)), "{posted:?}");
}

/// The cookies come from the token Steam gives the real client, and the pages from the web.
#[gpui::test]
fn the_case_history_is_read_with_the_cookies_steam_gives(cx: &mut TestAppContext) {
    let world = World::wired(Vec::new());
    world.web.serve(HISTORY, LAST_PAGE);
    let mut app = Running::start(world, cx);
    app.until(is_synced);
    // A history that was never read is read by looking at it.
    app.click("Cases");
    app.world.web.until_asked_times(HISTORY, 1);
    follow(&mut app);
    app.shows(&["Last synced 11/18/2026, 9:30:00 AM", SYNC_BUTTON]);

    app.click(SYNC_BUTTON);
    app.world.web.until_asked_times(HISTORY, 2);
    follow(&mut app);
    app.shows(&["Last synced 11/18/2026, 9:30:00 AM", SYNC_BUTTON]);
    let pages = app.world.web.asked(HISTORY);
    let own = format!("{HISTORY}{}/inventoryhistory/", RECORDED.steam_id);
    assert_eq!(pages.len(), 2);
    assert!(pages.iter().all(|page| page.starts_with(&own)), "{pages:?}");
    // The login cookie is the recorded account's, and its token was bought once.
    let cookies = app.world.web.cookies_sent(HISTORY);
    let ours = cookies
        .iter()
        .filter(|sent| sent.starts_with(&RECORDED.cookies[0]));
    assert_eq!(ours.count(), 2);
    assert_eq!(app.world.wire().asked("web token").len(), 1);
    let body = format!(r#"{{"accountId":"{}"}}"#, RECORDED.steam_id);
    assert_eq!(app.host.posted_to(CASES_SYNC), [body]);
    assert_eq!(app.world.wire().spent(), [""; 0]);
}

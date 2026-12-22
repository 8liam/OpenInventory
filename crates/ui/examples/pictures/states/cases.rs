use super::{ADDED, ALL_THEMES, BASE, ENDS, LIGHT, State};
use crate::harness::{Answers, Rule, Screen, TRADE};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::cases::types::{CasesResponse, HistorySyncState, HistorySyncStatus};
use oi_core::storage::config::storage_api;
use oi_ui::state::Route;

const CASES: State = State {
    route: Route::Cases,
    ..BASE
};

/// Another kind of opening, chosen on the page.
const KIND: State = State {
    widths: ENDS,
    full: true,
    ..CASES
};

/// The first sync of an account has just begun. The fixture has no Steam Community, so the
/// server's own sync has failed by the time of the picture, sooner or later.
fn begin_sync(screen: &Screen, account: &str) {
    let path = format!("{}?kind=case&account={account}", storage_api::CASES);
    let mut response: CasesResponse = screen.host.fetch(&path);
    response.sync = HistorySyncStatus {
        state: HistorySyncState::Running,
        pages: 0,
        events: 0,
        complete: false,
        message: None,
        last_sync_at: None,
    };
    let answer = serde_json::to_string(&response).unwrap();
    let rule = Rule::Answer(Ok(answer));
    screen.host.script.set(storage_api::CASES, rule);
}

pub static STATES: [State; 10] = [
    State {
        name: "cases",
        themes: ALL_THEMES,
        ..CASES
    },
    State {
        name: "cases-full",
        themes: &[LIGHT],
        full: true,
        ..CASES
    },
    State {
        name: "cases-all",
        account: ALL_ACCOUNTS,
        ..CASES
    },
    State {
        name: "cases-syncing",
        account: TRADE,
        arrange: |screen| begin_sync(screen, TRADE),
        ..CASES
    },
    State {
        name: "cases-souvenirs",
        prepare: |screen| screen.click("Souvenirs"),
        ..KIND
    },
    State {
        name: "cases-capsules",
        prepare: |screen| screen.click("Capsules"),
        ..KIND
    },
    State {
        name: "cases-trade-ups",
        prepare: |screen| screen.click("Trade-ups"),
        ..KIND
    },
    State {
        name: "cases-drops",
        prepare: |screen| screen.click("Drops"),
        ..KIND
    },
    State {
        name: "empty-cases",
        scenario: "empty",
        account: ADDED,
        widths: ENDS,
        arrange: |screen| begin_sync(screen, ADDED),
        ..CASES
    },
    State {
        name: "loading-cases",
        widths: ENDS,
        answers: Answers::Never,
        ..CASES
    },
];

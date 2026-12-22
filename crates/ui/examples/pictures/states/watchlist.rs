use super::{ADDED, ALL_THEMES, BASE, ENDS, EVERY_WIDTH, State, WIDE};
use crate::harness::{Answers, Screen};
use oi_ui::state::Route;
use std::time::Duration;

const WATCHLIST: State = State {
    route: Route::Watchlist,
    widths: ENDS,
    ..BASE
};

/// Types into the search of the watchlist and waits for what it finds.
fn search_market(screen: &mut Screen, words: &str) {
    screen.click("Search market items");
    screen.type_text(words);
    screen.wait(Duration::from_secs(1));
}

pub static STATES: [State; 7] = [
    State {
        name: "watchlist",
        widths: EVERY_WIDTH,
        themes: ALL_THEMES,
        ..WATCHLIST
    },
    State {
        name: "watchlist-euro",
        widths: EVERY_WIDTH,
        prices: ("EUR", "csfloat"),
        ..WATCHLIST
    },
    State {
        name: "watchlist-search",
        prepare: |screen| search_market(screen, "karambit"),
        ..WATCHLIST
    },
    State {
        name: "watchlist-search-empty",
        prepare: |screen| search_market(screen, "no such item"),
        ..WATCHLIST
    },
    State {
        name: "watchlist-sorted",
        widths: &[WIDE],
        prepare: |screen| screen.click("Change since added"),
        ..WATCHLIST
    },
    State {
        name: "empty-watchlist",
        scenario: "empty",
        account: ADDED,
        ..WATCHLIST
    },
    State {
        name: "loading-watchlist",
        answers: Answers::Never,
        ..WATCHLIST
    },
];

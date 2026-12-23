use super::{ADDED, ALL_THEMES, BASE, ENDS, LIGHT, State};
use crate::harness::{Answers, Rule, Screen};
use oi_core::storage::config::storage_api;
use oi_ui::state::Route;

const NO_OFFERS: &str = r#"{"offers":[],"isFinalOffer":false,"currency":"USD"}"#;

/// The button of the Sealed Genesis Terminal.
const ACTIVATE: &str = "Activate… 41000000007";

const TERMINALS: State = State {
    route: Route::Terminals,
    ..BASE
};

fn show_next_offer(screen: &mut Screen) {
    screen.click("Next offer…");
    screen.click("I understand I can't go back");
    screen.click("Show next offer");
}

pub static STATES: [State; 7] = [
    State {
        name: "terminals",
        themes: ALL_THEMES,
        ..TERMINALS
    },
    State {
        name: "terminals-activate",
        widths: ENDS,
        prepare: |screen| {
            // Below the window's edge on a phone.
            if screen.at(ACTIVATE).bottom() > screen.window_area().bottom() {
                screen.scroll_to(ACTIVATE);
            }
            screen.click(ACTIVATE);
            screen.shows(&["I understand this can't be undone"]);
        },
        ..TERMINALS
    },
    State {
        name: "terminals-next-offer",
        widths: ENDS,
        prepare: |screen| screen.click("Next offer…"),
        ..TERMINALS
    },
    State {
        name: "terminals-final-offer",
        widths: ENDS,
        themes: &[LIGHT],
        full: true,
        prepare: |screen| {
            show_next_offer(screen);
            show_next_offer(screen);
        },
        ..TERMINALS
    },
    State {
        name: "offer-empty",
        widths: ENDS,
        arrange: |screen| {
            let rule = Rule::Answer(Ok(NO_OFFERS.to_owned()));
            screen.host.script.set(storage_api::TERMINAL_OFFER, rule);
        },
        ..TERMINALS
    },
    State {
        name: "empty-terminals",
        scenario: "empty",
        account: ADDED,
        widths: ENDS,
        ..TERMINALS
    },
    State {
        name: "loading-terminals",
        widths: ENDS,
        answers: Answers::Never,
        ..TERMINALS
    },
];

use super::{ADDED, ALL_THEMES, BASE, ENDS, LIGHT, State};
use crate::harness::{Answers, Rule, Screen};
use gpui::point;
use oi_core::storage::config::storage_api;
use oi_ui::state::Route;

const NO_OFFERS: &str = r#"{"offers":[],"isFinalOffer":false,"currency":"USD"}"#;

const TERMINALS: State = State {
    route: Route::Terminals,
    ..BASE
};

/// Asks about the first Terminal of the list. Every sealed one has the button.
fn ask_to_activate(screen: &mut Screen) {
    let row = screen.at("Sealed Genesis Terminal").center().y;
    let column = screen.at("Activate…").center().x;
    screen.click_at(point(column, row));
}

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
        prepare: ask_to_activate,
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

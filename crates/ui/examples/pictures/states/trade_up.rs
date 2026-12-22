use super::{ADDED, ALL_THEMES, BASE, ENDS, LIGHT, State, TRADE};
use crate::harness::{Answers, Screen};
use gpui::{Pixels, ScrollDelta, ScrollEvent, point, px};
use oi_ui::state::Route;

const TRADE_UP: State = State {
    route: Route::TradeUp,
    ..BASE
};

/// The skin `tradeup-partial` picks, by its float, which no other of its rarity has.
const PARTIAL_FLOAT: &str = "0.5400";
/// From the search field to the middle of the list of skins.
const TO_MIDDLE: Pixels = px(188.0);
/// From the middle of a row on a phone down to its float.
const FLOAT_BELOW: Pixels = px(26.0);
const WHEEL_STEP: Pixels = px(120.0);
const MOST_STEPS: usize = 30;

/// React's pictures are taken with the pointer elsewhere.
fn step_aside(screen: &mut Screen) {
    screen.hover(point(px(1.0), px(1.0)));
}

fn press(screen: &mut Screen, text: &str) {
    screen.click(text);
    step_aside(screen);
}

fn open_finder(screen: &mut Screen) {
    press(screen, "EV finder");
}

/// Moves the list of skins down with the wheel, the pointer in its middle.
fn scroll_list(screen: &mut Screen, down: Pixels) {
    let search = screen.at("Search items");
    screen.cx.simulate_event(ScrollEvent {
        position: point(search.left() + px(100.0), search.center().y + TO_MIDDLE),
        delta: ScrollDelta::Pixels(point(px(0.0), -down)),
        ..ScrollEvent::default()
    });
    screen.settle();
}

/// Brings the skin into the middle of the list, where the browser puts what it clicks.
fn pick_partial(screen: &mut Screen) {
    let stacked = format!("Float: {PARTIAL_FLOAT}");
    let row = |screen: &mut Screen| {
        let beside = screen.find(PARTIAL_FLOAT).map(|float| float.center());
        beside.or_else(|| {
            let below = screen.find(&stacked)?.center();
            Some(point(below.x, below.y - FLOAT_BELOW))
        })
    };
    for _ in 0..MOST_STEPS {
        if row(screen).is_some() {
            break;
        }
        scroll_list(screen, WHEEL_STEP);
    }
    let middle = screen.at("Search items").center().y + TO_MIDDLE;
    if let Some(place) = row(screen) {
        scroll_list(screen, place.y - middle);
    }
    if let Some(place) = row(screen) {
        screen.click_at(place);
        step_aside(screen);
    }
}

pub static STATES: [State; 13] = [
    State {
        name: "tradeup",
        themes: ALL_THEMES,
        ..TRADE_UP
    },
    State {
        name: "tradeup-finder",
        themes: ALL_THEMES,
        prepare: open_finder,
        ..TRADE_UP
    },
    State {
        name: "tradeup-full",
        themes: &[LIGHT],
        full: true,
        ..TRADE_UP
    },
    State {
        name: "tradeup-finder-full",
        themes: &[LIGHT],
        full: true,
        prepare: open_finder,
        ..TRADE_UP
    },
    State {
        name: "tradeup-odds",
        widths: ENDS,
        full: true,
        prepare: |screen| press(screen, "Pick cheapest"),
        ..TRADE_UP
    },
    State {
        name: "tradeup-partial",
        widths: ENDS,
        prepare: pick_partial,
        ..TRADE_UP
    },
    State {
        name: "tradeup-covert",
        widths: ENDS,
        full: true,
        prepare: |screen| {
            press(screen, "Covert");
            press(screen, "Pick cheapest");
        },
        ..TRADE_UP
    },
    State {
        name: "tradeup-no-skins",
        account: TRADE,
        widths: ENDS,
        prepare: |screen| press(screen, "Consumer"),
        ..TRADE_UP
    },
    State {
        name: "tradeup-finder-select",
        widths: ENDS,
        prepare: |screen| {
            open_finder(screen);
            press(screen, "Include all");
        },
        ..TRADE_UP
    },
    State {
        name: "tradeup-finder-empty",
        widths: ENDS,
        prepare: |screen| {
            open_finder(screen);
            press(screen, "Include all");
            press(screen, "StatTrak only");
        },
        ..TRADE_UP
    },
    State {
        name: "tradeup-finder-open",
        widths: ENDS,
        full: true,
        prepare: |screen| {
            open_finder(screen);
            press(screen, "Contract #1");
        },
        ..TRADE_UP
    },
    State {
        name: "empty-tradeup",
        scenario: "empty",
        account: ADDED,
        widths: ENDS,
        ..TRADE_UP
    },
    State {
        name: "loading-tradeup",
        widths: ENDS,
        answers: Answers::Never,
        ..TRADE_UP
    },
];

//! Every state there is a picture of. The names are those of `scripts/parity/shots/states/`, which
//! is how a picture finds its reference.

mod cases;
mod items;
mod settings;
mod storage;
mod terminals;
mod trade_up;
mod watchlist;

use crate::harness::{Answers, MAIN, Screen, TRADE};
use gpui::{ScrollDelta, ScrollEvent, point, px};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_ui::state::Route;

const ADDED: &str = "76561198000000003";

pub struct State {
    pub name: &'static str,
    pub route: Route,
    /// A key of `fixtures/parity/scenarios.json`.
    pub scenario: &'static str,
    pub account: &'static str,
    widths: &'static [Width],
    themes: &'static [Theme],
    /// In a window tall enough for the whole page.
    full: bool,
    /// What the page gets when it asks for its data.
    pub answers: Answers,
    /// The display currency and the marketplace.
    prices: (&'static str, &'static str),
    /// What to do before the page opens: choose the answers to some requests.
    pub arrange: fn(&Screen),
    /// What to do once the page is there: click, hover, press a key.
    pub prepare: fn(&mut Screen),
}

struct Width {
    width: u16,
    height: u16,
    full_height: u16,
}

pub struct Theme {
    name: &'static str,
    scheme: &'static str,
    palette: &'static str,
}

const WIDE: Width = Width {
    width: 1440,
    height: 900,
    full_height: 2400,
};
const MEDIUM: Width = Width {
    width: 1024,
    height: 768,
    full_height: 3200,
};
const NARROW: Width = Width {
    width: 390,
    height: 844,
    full_height: 5200,
};
const EVERY_WIDTH: &[Width] = &[WIDE, MEDIUM, NARROW];
const ENDS: &[Width] = &[WIDE, NARROW];

const LIGHT: Theme = Theme {
    name: "light",
    scheme: "light",
    palette: "default",
};
const DARK: Theme = Theme {
    name: "dark",
    scheme: "dark",
    palette: "default",
};
/// A page that is only longer than the window.
const ONLY_LIGHT: &[Theme] = &[LIGHT];
const NORD_DARK: Theme = Theme {
    name: "nord-dark",
    scheme: "dark",
    palette: "nord",
};
const SOLARIZED_LIGHT: Theme = Theme {
    name: "solarized-light",
    scheme: "light",
    palette: "solarized",
};
const BOTH: &[Theme] = &[LIGHT, DARK];
const ALL_THEMES: &[Theme] = &[LIGHT, DARK, NORD_DARK, SOLARIZED_LIGHT];

/// The main account's page as it opens. A state names what it does differently.
const BASE: State = State {
    name: "",
    route: Route::Dashboard,
    scenario: "main",
    account: MAIN,
    widths: EVERY_WIDTH,
    themes: BOTH,
    full: false,
    answers: Answers::FromServer,
    prices: ("USD", "buff163"),
    arrange: |_| {},
    prepare: |_| {},
};

/// Ticks `first` and the rows after it, until there are `count`. The bar that opens pushes the rows
/// down, and in a narrow window out of sight, so all but the first are reached with the keys.
fn tick_rows(screen: &mut Screen, first: &str, count: usize) {
    screen.click(first);
    for _ in 1..count {
        screen.press("down");
        screen.press("space");
    }
    // Whoever uses the pointer sees no ring of the keyboard.
    screen.hover(point(px(1.0), px(1.0)));
}

/// Turns the wheel over `text` until what is under it ends.
fn scroll_to_end(screen: &mut Screen, text: &str) {
    let position = screen.at(text).center();
    screen.cx.simulate_event(ScrollEvent {
        position,
        delta: ScrollDelta::Pixels(point(px(0.0), px(-10_000.0))),
        ..ScrollEvent::default()
    });
    screen.settle();
}

/// Every state, page by page.
pub fn states() -> impl Iterator<Item = &'static State> {
    let pages = DASHBOARD.iter().chain(&cases::STATES);
    let pages = pages.chain(&items::STATES).chain(&storage::STATES);
    pages
        .chain(&terminals::STATES)
        .chain(&trade_up::STATES)
        .chain(&watchlist::STATES)
        .chain(&settings::STATES)
}

static DASHBOARD: [State; 11] = [
    State {
        name: "dashboard",
        themes: ALL_THEMES,
        ..BASE
    },
    State {
        name: "dashboard-full",
        themes: ONLY_LIGHT,
        full: true,
        ..BASE
    },
    State {
        name: "dashboard-all",
        account: ALL_ACCOUNTS,
        ..BASE
    },
    State {
        name: "dashboard-trade",
        account: TRADE,
        ..BASE
    },
    State {
        name: "dashboard-range",
        widths: ENDS,
        prepare: |screen| screen.click("1M"),
        ..BASE
    },
    State {
        name: "dashboard-series",
        widths: ENDS,
        prepare: |screen| screen.click("Storage units"),
        ..BASE
    },
    State {
        name: "dashboard-breakdown-wear",
        widths: ENDS,
        full: true,
        prepare: |screen| screen.click("Wear"),
        ..BASE
    },
    State {
        name: "dashboard-chart-hover",
        widths: &[WIDE],
        prepare: |screen| {
            // The middle of the chart with its labels.
            let top = screen.at("$336K").center().y;
            screen.hover(point(px(832.0), top + px(80.0)));
        },
        ..BASE
    },
    State {
        name: "empty-dashboard",
        scenario: "empty",
        account: ADDED,
        widths: ENDS,
        ..BASE
    },
    State {
        name: "loading-dashboard",
        widths: ENDS,
        answers: Answers::Never,
        ..BASE
    },
    State {
        name: "loading-units-dashboard",
        scenario: "loading-units",
        widths: ENDS,
        ..BASE
    },
];

/// One picture of a state.
pub struct Shot<'a> {
    pub state: &'a State,
    width: &'a Width,
    theme: &'a Theme,
}

impl State {
    pub fn shots(&self) -> impl Iterator<Item = Shot<'_>> {
        self.widths.iter().flat_map(move |width| {
            let state = self;
            self.themes.iter().map(move |theme| Shot {
                state,
                width,
                theme,
            })
        })
    }
}

impl Shot<'_> {
    pub fn name(&self) -> String {
        format!(
            "{}.{}.{}",
            self.state.name, self.width.width, self.theme.name
        )
    }

    pub fn window(&self) -> (f32, f32) {
        let Width {
            width,
            height,
            full_height,
        } = *self.width;
        let height = if self.state.full { full_height } else { height };
        (width.into(), height.into())
    }

    /// What the app has stored: the reference's settings in this theme.
    pub fn settings(&self) -> String {
        let (currency, marketplace) = self.state.prices;
        serde_json::json!({
            "currency": currency,
            "marketplace": marketplace,
            "defaultSort": "price",
            "floatThreshold": "3",
            "colorScheme": self.theme.scheme,
            "palette": self.theme.palette,
        })
        .to_string()
    }
}

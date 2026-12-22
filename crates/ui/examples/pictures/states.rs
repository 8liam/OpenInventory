//! Every state there is a picture of. The names are those of `scripts/parity/shots/states/`, which
//! is how a picture finds its reference.

use crate::harness::{Answers, MAIN, Screen, TRADE};
use gpui::{point, px};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::settings::tabs_config::SettingsTab;
use oi_ui::state::Route;
use std::time::Duration;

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
    prepare: |_| {},
};

/// A category of the settings, before anything is done to it.
const SETTINGS: State = State {
    route: Route::Settings,
    widths: ENDS,
    ..BASE
};

const WATCHLIST: State = State {
    route: Route::Watchlist,
    widths: ENDS,
    ..BASE
};

/// Before the first account.
const SIGN_IN: State = State {
    scenario: "no-accounts",
    widths: ENDS,
    ..BASE
};

fn open_settings(screen: &mut Screen, tab: SettingsTab) {
    screen.app(|app, cx| app.open_settings(tab, cx));
}

/// Types into the search of the watchlist and waits for what it finds.
fn search_market(screen: &mut Screen, words: &str) {
    screen.click("Search market items");
    screen.type_text(words);
    screen.wait(Duration::from_secs(1));
}

/// Opens a select in a category of the settings.
fn open_select(screen: &mut Screen, tab: SettingsTab, label: &str) {
    open_settings(screen, tab);
    screen.click(label);
}

fn add_account(screen: &mut Screen) {
    open_settings(screen, SettingsTab::Accounts);
    screen.click("Add account");
}

/// Asks for a code, and shows what the server makes of it.
fn add_account_code(screen: &mut Screen) {
    add_account(screen);
    screen.click("Show QR code");
    let state = screen.settled_state();
    screen.show(&state);
}

pub const STATES: [State; 42] = [
    State {
        name: "dashboard",
        themes: ALL_THEMES,
        ..BASE
    },
    State {
        name: "dashboard-full",
        themes: &[LIGHT],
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
    State {
        name: "settings-appearance",
        widths: EVERY_WIDTH,
        themes: ALL_THEMES,
        ..SETTINGS
    },
    State {
        name: "settings-appearance-full",
        widths: EVERY_WIDTH,
        themes: &[LIGHT],
        full: true,
        ..SETTINGS
    },
    State {
        name: "settings-items",
        widths: EVERY_WIDTH,
        themes: ALL_THEMES,
        prepare: |screen| open_settings(screen, SettingsTab::Items),
        ..SETTINGS
    },
    State {
        name: "settings-pricing",
        widths: EVERY_WIDTH,
        themes: ALL_THEMES,
        prepare: |screen| open_settings(screen, SettingsTab::Pricing),
        ..SETTINGS
    },
    State {
        name: "settings-accounts",
        widths: EVERY_WIDTH,
        themes: ALL_THEMES,
        prepare: |screen| open_settings(screen, SettingsTab::Accounts),
        ..SETTINGS
    },
    State {
        name: "settings-data",
        widths: EVERY_WIDTH,
        themes: ALL_THEMES,
        prepare: |screen| open_settings(screen, SettingsTab::Data),
        ..SETTINGS
    },
    State {
        name: "settings-currency",
        prepare: |screen| open_select(screen, SettingsTab::Pricing, "Display currency"),
        ..SETTINGS
    },
    State {
        name: "settings-marketplace",
        prepare: |screen| open_select(screen, SettingsTab::Pricing, "Default marketplace"),
        ..SETTINGS
    },
    State {
        name: "settings-sort",
        prepare: |screen| open_select(screen, SettingsTab::Items, "Default card sort"),
        ..SETTINGS
    },
    State {
        name: "settings-label",
        prepare: |screen| open_select(screen, SettingsTab::Accounts, "Label for Parity Main"),
        ..SETTINGS
    },
    State {
        name: "settings-remove-account",
        prepare: |screen| {
            open_settings(screen, SettingsTab::Accounts);
            // Every row has one, and the last is the other account's.
            let row = screen.at("Label for Parity Main").center().y;
            let column = screen.at("Remove").center().x;
            screen.click_at(point(column, row));
        },
        ..SETTINGS
    },
    State {
        name: "settings-reset",
        prepare: |screen| {
            open_settings(screen, SettingsTab::Data);
            screen.click("Reset");
        },
        ..SETTINGS
    },
    State {
        name: "account-error-settings",
        scenario: "account-error",
        prepare: |screen| open_settings(screen, SettingsTab::Accounts),
        ..SETTINGS
    },
    State {
        name: "add-account",
        prepare: add_account,
        ..SETTINGS
    },
    State {
        name: "add-account-qr",
        prepare: add_account_code,
        ..SETTINGS
    },
    State {
        name: "add-account-done",
        scenario: "add-account",
        prepare: add_account_code,
        ..SETTINGS
    },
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
    State {
        name: "sign-in",
        ..SIGN_IN
    },
    State {
        name: "sign-in-qr",
        scenario: "qr-pending",
        ..SIGN_IN
    },
    State {
        name: "sign-in-connecting",
        scenario: "qr-connecting",
        ..SIGN_IN
    },
    State {
        name: "sign-in-error",
        scenario: "login-error",
        ..SIGN_IN
    },
    State {
        name: "account-error",
        route: Route::Items,
        scenario: "account-error",
        widths: ENDS,
        ..BASE
    },
    State {
        name: "account-error-all",
        scenario: "account-error",
        account: ALL_ACCOUNTS,
        widths: ENDS,
        ..BASE
    },
    State {
        name: "connecting",
        route: Route::Items,
        scenario: "connecting",
        widths: ENDS,
        ..BASE
    },
    State {
        name: "account-switcher",
        widths: ENDS,
        prepare: |screen| {
            // The button beside the account: in the header, or at the foot of the sidebar.
            let is_in_header = screen.at("Main · Connected").top() < px(100.0);
            screen.click_at(if is_in_header {
                point(px(356.0), px(28.0))
            } else {
                point(px(195.0), px(842.0))
            });
        },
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

use super::{ALL_THEMES, BASE, ENDS, EVERY_WIDTH, LIGHT, State};
use crate::harness::Screen;
use gpui::{point, px};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::settings::tabs_config::SettingsTab;
use oi_ui::state::Route;

/// A category of the settings, before anything is done to it.
const SETTINGS: State = State {
    route: Route::Settings,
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

pub static STATES: [State; 24] = [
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

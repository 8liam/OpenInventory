//! The settings page: each choice shows at once and is there again after a restart.

use crate::harness::{Answers, Screen, Start};
use gpui::TestAppContext;
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::items::item_sort_config::ItemSortId;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::settings::config::{Currency, FloatThresholdId, Marketplace};
use oi_core::settings::tabs_config::SettingsTab;
use oi_core::settings::types::Settings;
use oi_core::theme::{ColorScheme, PaletteId};
use oi_ui::state::Route;
use oi_ui::theme::colors;

const RESET_TITLE: &str = "Reset all preferences?";
const REFRESH: &str = "Refresh prices and units";

fn open(tab: SettingsTab, cx: &mut TestAppContext) -> Screen {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.app(|app, cx| app.open_settings(tab, cx));
    screen
}

fn settings(screen: &mut Screen) -> Settings {
    screen.app(|app, _| *app.settings())
}

#[gpui::test]
fn the_categories_take_turns(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.click("Settings");
    screen.shows(&["Stored on this computer.", "Nord"]);
    screen.click("Pricing");
    screen.shows(&["Display currency", "Default marketplace"]);
    screen.hides(&["Nord"]);
    screen.click("Accounts");
    screen.shows(&["Add account"]);
    screen.hides(&["Display currency"]);
    screen.click("Data");
    screen.shows(&["Reset"]);
    screen.hides(&["Add account"]);
    // The settings open at the first category the next time.
    screen.open_page(Route::Dashboard);
    screen.click("Settings");
    screen.shows(&["Nord"]);
}

#[gpui::test]
fn the_look_changes_at_once_and_stays(cx: &mut TestAppContext) {
    let mut screen = open(SettingsTab::Appearance, cx);
    let background = |screen: &mut Screen| screen.cx.update(|_, cx| colors(cx).background);
    let light = background(&mut screen);
    screen.click("Dark");
    assert_eq!(settings(&mut screen).color_scheme, ColorScheme::Dark);
    let dark = background(&mut screen);
    assert_ne!(dark, light);
    screen.click("Nord");
    assert_eq!(settings(&mut screen).palette, PaletteId::Nord);
    let nord = background(&mut screen);
    assert_ne!(nord, dark);
    // The arrow keys choose too.
    screen.press("left");
    assert_eq!(settings(&mut screen).palette, PaletteId::TokyoNight);
    screen.press("right");

    let mut screen = screen.restart(cx);
    let stored = settings(&mut screen);
    assert_eq!(
        (stored.color_scheme, stored.palette),
        (ColorScheme::Dark, PaletteId::Nord)
    );
    assert_eq!(background(&mut screen), nord);
}

#[gpui::test]
fn the_settings_of_items_are_stored(cx: &mut TestAppContext) {
    let mut screen = open(SettingsTab::Items, cx);
    screen.click("Cards");
    screen.click("Off");
    screen.click("Default card sort");
    screen.click("Name: A to Z");
    screen.hides(&["Name: Z to A"]);

    let mut screen = screen.restart(cx);
    let view = screen.app(|app, _| app.item_view());
    assert_eq!(view, ItemViewMode::Grid);
    let stored = settings(&mut screen);
    assert_eq!(stored.float_threshold, FloatThresholdId::Off);
    assert_eq!(stored.default_sort, ItemSortId::NameAsc);
}

#[gpui::test]
fn the_settings_of_prices_change_the_prices_and_are_stored(cx: &mut TestAppContext) {
    let mut screen = open(SettingsTab::Pricing, cx);
    screen.click("Display currency");
    // The list is longer than its box and opens at the chosen one, so EUR is out of sight.
    screen.type_text("eur");
    screen.press("enter");
    assert_eq!(settings(&mut screen).currency, Currency::Eur);
    screen.click("Default marketplace");
    screen.click("CSFloat");
    screen.click("Dashboard");
    screen.hides(&["$244,190.08"]);
    screen.shows(&["Prices updated just now from CSFloat"]);

    let mut screen = screen.restart(cx);
    let stored = settings(&mut screen);
    assert_eq!(
        (stored.currency, stored.marketplace),
        (Currency::Eur, Marketplace::Csfloat)
    );
}

#[gpui::test]
fn a_refresh_asks_for_every_account_in_view_and_says_what_failed(cx: &mut TestAppContext) {
    let start = Start {
        account: ALL_ACCOUNTS,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    screen.app(|app, cx| app.open_settings(SettingsTab::Data, cx));
    screen.shows(&["Covers: all accounts"]);
    let path = "/api/refresh?currency=USD&marketplace=buff163";
    screen.click(REFRESH);
    assert_eq!(
        screen.host.posted_to(path),
        [
            r#"{"accountId":"76561198000000001"}"#,
            r#"{"accountId":"76561198000000002"}"#
        ]
    );
    screen.host.answers.set(Answers::Failure);
    screen.click(REFRESH);
    screen.shows(&[
        "Refresh failed. Parity Main: The price list is unreadable A very long Steam persona name: The price list is unreadable",
    ]);
}

#[gpui::test]
fn a_reset_asks_first(cx: &mut TestAppContext) {
    let mut screen = open(SettingsTab::Data, cx);
    let changed = |screen: &mut Screen| settings(screen).currency == Currency::Eur;
    screen.app(|app, cx| app.change_settings(|settings| settings.currency = Currency::Eur, cx));
    screen.click("Reset");
    screen.shows(&[RESET_TITLE, "This restores the defaults for this app."]);
    // The red button does nothing before the box is ticked.
    screen.click("Reset preferences");
    assert!(changed(&mut screen));
    screen.click("Cancel");
    screen.hides(&[RESET_TITLE]);
    assert!(changed(&mut screen));

    screen.click("Reset");
    screen.click("I understand my preferences will be reset");
    screen.click("Reset preferences");
    screen.hides(&[RESET_TITLE]);
    assert!(!changed(&mut screen));
    let mut screen = screen.restart(cx);
    assert!(!changed(&mut screen));
}

/// Older versions of the app stored fewer settings.
#[gpui::test]
fn stored_settings_without_some_fields_keep_the_rest(cx: &mut TestAppContext) {
    let start = Start {
        settings: r#"{"currency":"EUR","marketplace":"csfloat"}"#,
        ..Start::default()
    };
    let mut screen = Screen::open(&start, cx);
    let kept = Settings {
        currency: Currency::Eur,
        marketplace: Marketplace::Csfloat,
        ..Settings::default()
    };
    assert_eq!(settings(&mut screen), kept);
    // The next change stores them whole.
    screen.app(|app, cx| app.change_settings(|settings| settings.palette = PaletteId::Nord, cx));
    let mut screen = screen.restart(cx);
    let palette = PaletteId::Nord;
    assert_eq!(settings(&mut screen), Settings { palette, ..kept });
}

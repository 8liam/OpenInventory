//! What the app remembers for the pages: settings, the view of the items, and what a link asks for.

use crate::harness::{Screen, Start};
use gpui::TestAppContext;
use oi_core::items::view_mode::{ItemViewMode, VIEW_MODE_STORAGE_KEY};
use oi_core::settings::config::{Currency, SETTINGS_STORAGE_KEY};
use oi_core::theme::ColorScheme;
use oi_ui::platform::Host;
use oi_ui::state::Route;
use oi_ui::theme::colors;

#[gpui::test]
fn a_changed_setting_is_stored_and_shows_at_once(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.shows(&["$244,190.08"]);
    let before = screen.cx.update(|_, cx| colors(cx).background);
    screen.app(|app, cx| {
        app.change_settings(
            |settings| {
                settings.currency = Currency::Eur;
                settings.color_scheme = ColorScheme::Dark;
            },
            cx,
        );
    });
    screen.hides(&["$244,190.08"]);
    assert_ne!(screen.cx.update(|_, cx| colors(cx).background), before);
    let stored = screen.host.read_stored(SETTINGS_STORAGE_KEY);
    assert_eq!(
        stored.as_deref(),
        Some(
            r#"{"currency":"EUR","marketplace":"buff163","colorScheme":"dark","palette":"default","defaultSort":"price-desc","floatThreshold":"3"}"#
        )
    );
}

#[gpui::test]
fn a_reset_brings_back_the_settings_and_the_list(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    let stored = |screen: &Screen| screen.host.read_stored(VIEW_MODE_STORAGE_KEY);
    screen.app(|app, cx| {
        app.set_item_view(ItemViewMode::Grid, cx);
        app.change_settings(|settings| settings.currency = Currency::Gbp, cx);
    });
    assert_eq!(stored(&screen).as_deref(), Some("grid"));
    screen.app(|app, cx| app.reset_settings(cx));
    assert_eq!(stored(&screen).as_deref(), Some("list"));
    screen.app(|app, _| assert_eq!(app.currency(), "USD"));
}

#[gpui::test]
fn an_item_opens_the_items_page_searched_for_it(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.click("EMS Katowice 2014 Legends");
    let opened = screen.app(|app, _| (app.route(), app.items_search().clone()));
    assert_eq!(opened, (Route::Items, "EMS Katowice 2014 Legends".into()));
    // The entry in the navigation is a link without a search.
    screen.click("Dashboard");
    screen.click("Watchlist");
    screen.open_page(Route::Items);
    screen.app(|app, _| assert_eq!(app.items_search(), ""));
}

/// Several items share a name, so a float is found by the item's id.
#[gpui::test]
fn a_float_opens_the_items_page_searched_for_that_one_item(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.click("Lightning Strike (Factory New)");
    let search = screen.app(|app, _| app.items_search().clone());
    assert_eq!(search, "76561198000000001:inventory:41000000168");
}

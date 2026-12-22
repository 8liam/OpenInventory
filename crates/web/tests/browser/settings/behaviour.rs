//! Ports the tests of the settings components, and checks the page that holds them.

use crate::support::fixtures::{STEAM_ID_A, account_state, app_snapshot};
use crate::support::{
    FakeApi, Reply, all, button, click, exists, find, focused, mount, mount_at, named, press,
    settle, shows_text, text_of, until,
};
use leptos::prelude::*;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::settings::config::{Currency, FloatThresholdId, Marketplace};
use oi_core::settings::types::Settings;
use oi_core::theme::{ColorScheme, PaletteId};
use oi_web::components::settings_appearance::SettingsAppearance;
use oi_web::components::settings_data::SettingsData;
use oi_web::components::settings_items::SettingsItems;
use oi_web::components::settings_nav::{SettingsNav, SettingsNavItem};
use oi_web::components::settings_pricing::SettingsPricing;
use oi_web::icons;
use oi_web::routes::SettingsPage;
use oi_web::stores::{SETTINGS, VIEW_MODE, reset_settings, update_settings};
use serde_json::json;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

fn settings() -> Settings {
    SETTINGS.get_untracked()
}

fn is_checked(radio: &HtmlElement) -> bool {
    radio.get_attribute("aria-checked").as_deref() == Some("true")
}

#[wasm_bindgen_test]
async fn the_nav_marks_the_current_category_and_reports_another() {
    let value = RwSignal::new("look");
    let host = mount(move || {
        let item = |id, label, icon| SettingsNavItem { id, label, icon };
        view! {
            <SettingsNav
                aria_label="Settings"
                items=vec![
                    item("general", "General", &icons::SETTINGS),
                    item("look", "Look", &icons::PALETTE),
                ]
                value=value
                on_change=move |id| value.set(id)
            />
        }
    })
    .await;
    named(&host, "nav", "Settings");
    let current = || text_of(&find(&host, "button[aria-current=page]"));
    assert_eq!(current(), "Look");
    click(&button(&host, "General")).await;
    assert_eq!(current(), "General");
    assert_eq!(all(&host, "[aria-current]").len(), 1);
}

#[wasm_bindgen_test]
async fn appearance_choices_are_saved() {
    reset_settings();
    let host = mount(|| view! { <SettingsAppearance /> }).await;
    let schemes = named(&host, "[role=radiogroup]", "Colour scheme");
    let themes = named(&host, "[role=radiogroup]", "Theme");
    assert_eq!(all(&schemes, "[role=radio]").len(), 3);
    assert_eq!(all(&themes, "[role=radio]").len(), 10);

    let dark = named(&schemes, "[role=radio]", "Dark");
    click(&dark).await;
    assert_eq!(settings().color_scheme, ColorScheme::Dark);
    assert!(is_checked(&dark));

    let nord = named(&themes, "[role=radio]", "Nord");
    click(&nord).await;
    assert_eq!(settings().palette, PaletteId::Nord);
    assert!(is_checked(&nord));
    assert_eq!(all(&themes, "[aria-checked=true]").len(), 1);
    // The arrow keys choose too.
    press("ArrowLeft").await;
    assert_eq!(settings().palette, PaletteId::TokyoNight);
    assert_eq!(
        focused(),
        Some(named(&themes, "[role=radio]", "Tokyo Night"))
    );
    reset_settings();
}

#[wasm_bindgen_test]
async fn item_settings_are_saved() {
    reset_settings();
    VIEW_MODE.set(ItemViewMode::List);
    let host = mount(|| view! { <SettingsItems /> }).await;
    assert!(is_checked(&named(&host, "[role=radio]", "List")));
    click(&named(&host, "[role=radio]", "Cards")).await;
    assert_eq!(VIEW_MODE.get_untracked(), ItemViewMode::Grid);

    click(&named(&host, "[role=radio]", "Off")).await;
    assert_eq!(settings().float_threshold, FloatThresholdId::Off);

    click(&named(&host, "[role=combobox]", "Default card sort")).await;
    assert_eq!(all(&host, "[role=option]").len(), 7);
    let before = settings().default_sort;
    click(&find(&host, "[role=option][aria-selected=false]")).await;
    assert_ne!(settings().default_sort, before);
    VIEW_MODE.set(ItemViewMode::List);
    reset_settings();
}

#[wasm_bindgen_test]
async fn pricing_choices_are_saved() {
    reset_settings();
    let host = mount(|| view! { <SettingsPricing /> }).await;
    let currency = named(&host, "[role=combobox]", "Display currency");
    assert!(shows_text(&currency, "USD"));
    click(&currency).await;
    click(&named(&host, "[role=option]", "EUR")).await;
    assert_eq!(settings().currency, Currency::Eur);

    click(&named(&host, "[role=combobox]", "Default marketplace")).await;
    click(&named(&host, "[role=option]", "CSFloat")).await;
    assert_eq!(settings().marketplace, Marketplace::Csfloat);
    reset_settings();
}

#[wasm_bindgen_test]
async fn refreshing_posts_every_account_in_view_and_says_what_failed() {
    let api = FakeApi::install();
    let host = mount(|| view! { <SettingsData /> }).await;
    api.push(&app_snapshot([account_state(STEAM_ID_A)])).await;
    let refresh = button(&host, "Refresh prices and units");
    click(&refresh).await;
    let calls = api.calls_to("/api/refresh");
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].body, Some(json!({ "accountId": STEAM_ID_A })));
    settle().await;

    api.respond("/api/refresh", |_| {
        Reply::status(500, json!({ "error": "steam down" }))
    });
    click(&refresh).await;
    until(|| exists(&host, "[role=alert]")).await;
    assert!(shows_text(&find(&host, "[role=alert]"), "steam down"));
}

#[wasm_bindgen_test]
async fn resetting_asks_first() {
    let _api = FakeApi::install();
    update_settings(|settings| settings.currency = Currency::Eur);
    let host = mount(|| view! { <SettingsData /> }).await;
    click(&button(&host, "Reset")).await;
    assert_eq!(settings().currency, Currency::Eur);
    click(&find(&host, "dialog input")).await;
    click(&button(&host, "Reset preferences")).await;
    until(|| settings().currency == Currency::Usd).await;
    until(|| !exists(&host, "dialog[open]")).await;
}

#[wasm_bindgen_test]
async fn the_page_opens_the_category_in_the_address_and_keeps_it_there() {
    let _api = FakeApi::install();
    let host = mount_at("/settings?tab=pricing", || view! { <SettingsPage /> }).await;
    named(&host, "[role=combobox]", "Display currency");
    click(&button(&host, "Data")).await;
    assert_eq!(window().location().search().unwrap(), "?tab=data");
    button(&host, "Refresh prices and units");
    assert!(!exists(&host, "[role=combobox]"));
    drop(host);

    let host = mount_at("/settings?tab=nonsense", || view! { <SettingsPage /> }).await;
    named(&host, "[role=radiogroup]", "Theme");
}

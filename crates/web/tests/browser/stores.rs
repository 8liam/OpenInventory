//! The global stores: what they keep in `localStorage`, and the theme they put on the page.

use crate::support::{mount, settle, text_of};
use leptos::prelude::*;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::settings::config::Currency;
use oi_core::settings::types::Settings;
use oi_core::theme::{ColorScheme, PaletteId};
use oi_web::stores::{SETTINGS, Store, VIEW_MODE, reset_settings, update_settings};
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlElement, Storage};

const SETTINGS_KEY: &str = "openinventory:settings";
const VIEW_MODE_KEY: &str = "openinventory.itemView";

fn storage() -> Storage {
    window().local_storage().unwrap().unwrap()
}

fn stored(key: &str) -> Option<String> {
    storage().get_item(key).unwrap()
}

fn root() -> HtmlElement {
    document().document_element().unwrap().unchecked_into()
}

fn token(name: &str) -> String {
    root().style().get_property_value(name).unwrap()
}

#[wasm_bindgen_test]
async fn a_changed_setting_is_stored_as_the_typescript_app_stored_it() {
    reset_settings();
    let host = mount(|| view! { {move || SETTINGS.with(|settings| settings.price_query())} }).await;
    assert_eq!(text_of(&host), "currency=USD&marketplace=buff163");
    update_settings(|settings| settings.currency = Currency::Eur);
    settle().await;
    assert_eq!(text_of(&host), "currency=EUR&marketplace=buff163");
    assert_eq!(
        stored(SETTINGS_KEY).as_deref(),
        Some(
            r#"{"currency":"EUR","marketplace":"buff163","colorScheme":"system","palette":"default","defaultSort":"price-desc","floatThreshold":"3"}"#
        )
    );
}

#[wasm_bindgen_test]
fn a_store_starts_from_what_was_stored() {
    storage()
        .set_item(SETTINGS_KEY, r#"{"currency":"GBP","theme":"dark"}"#)
        .unwrap();
    let settings = Store::<Settings>::new().get_untracked();
    assert_eq!(settings.currency, Currency::Gbp);
    assert_eq!(settings.color_scheme, ColorScheme::Dark);

    storage().set_item(VIEW_MODE_KEY, "grid").unwrap();
    assert_eq!(
        Store::<ItemViewMode>::new().get_untracked(),
        ItemViewMode::Grid
    );
    storage().set_item(VIEW_MODE_KEY, "tiles").unwrap();
    assert_eq!(
        Store::<ItemViewMode>::new().get_untracked(),
        ItemViewMode::List
    );
}

#[wasm_bindgen_test]
fn the_view_mode_is_stored_bare_and_reset_with_the_settings() {
    VIEW_MODE.set(ItemViewMode::Grid);
    assert_eq!(stored(VIEW_MODE_KEY).as_deref(), Some("grid"));
    reset_settings();
    assert_eq!(VIEW_MODE.get_untracked(), ItemViewMode::List);
    assert_eq!(stored(VIEW_MODE_KEY).as_deref(), Some("list"));
}

#[wasm_bindgen_test]
fn a_theme_goes_on_the_root_element_and_leaves_nothing_behind() {
    update_settings(|settings| {
        settings.color_scheme = ColorScheme::Dark;
        settings.palette = PaletteId::Nord;
    });
    assert_eq!(root().get_attribute("data-theme").as_deref(), Some("dark"));
    assert_eq!(
        root().get_attribute("data-palette").as_deref(),
        Some("nord")
    );
    assert_eq!(token("color-scheme"), "dark");
    assert_eq!(token("--background"), "#2e3440");
    update_settings(|settings| settings.color_scheme = ColorScheme::Light);
    assert_eq!(root().get_attribute("data-theme").as_deref(), Some("light"));
    assert_ne!(token("--background"), "#2e3440");
    reset_settings();
    assert_eq!(
        root().get_attribute("data-palette").as_deref(),
        Some("default")
    );
}

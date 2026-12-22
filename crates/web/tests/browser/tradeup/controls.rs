//! `rarity-picker.test.tsx` and `tradeup-finder-controls.test.tsx`, ported.

use super::samples::GOLDEN;
use crate::support::{Golden, click, find, focused, mount, named, press};
use leptos::prelude::*;
use oi_core::items::tradeup_types::TradeUpStatTrakFilter;
use oi_web::components::rarity_picker::{RarityOption, RarityPicker};
use oi_web::components::tradeup_finder_controls::{
    INCLUDE_STORAGE, STAT_TRAK_LABEL, TITLE, TradeUpFinderControls,
};
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlInputElement;

const RARITIES: [RarityOption; 3] = [
    RarityOption {
        id: "a",
        label: "Consumer",
        color: "#999999",
    },
    RarityOption {
        id: "b",
        label: "Industrial",
        color: "#5599ff",
    },
    RarityOption {
        id: "c",
        label: "Mil-spec",
        color: "#3355ff",
    },
];

macro_rules! mount_picker {
    ($value:expr, $on_change:expr) => {
        mount(move || {
            view! {
                <RarityPicker
                    label="Input rarity"
                    options=RARITIES.to_vec()
                    value=$value
                    on_change=$on_change
                />
            }
        })
        .await
    };
}

#[wasm_bindgen_test]
async fn the_picker_renders_as_react_does() {
    let host = mount_picker!("b", |_| ());
    Golden::new(GOLDEN).assert("rarity picker", &host);
    let host = mount_picker!("z", |_| ());
    Golden::new(GOLDEN).assert("rarity picker with an unknown value", &host);
}

#[wasm_bindgen_test]
async fn a_click_picks_and_the_name_follows() {
    let value = RwSignal::new("a");
    let host = mount_picker!(value, move |id| value.set(id));
    click(&named(&host, "[role=radio]", "Mil-spec")).await;
    assert_eq!(value.get_untracked(), "c");
    let chosen = named(&host, "[aria-checked=true]", "Mil-spec");
    assert_eq!(chosen.get_attribute("tabindex").as_deref(), Some("0"));
    assert_eq!(
        find(&host, "div > span:last-child")
            .text_content()
            .as_deref(),
        Some("Mil-spec")
    );
}

#[wasm_bindgen_test]
async fn arrow_keys_move_and_wrap_but_home_and_end_do_not() {
    let value = RwSignal::new("c");
    let host = mount_picker!(value, move |id| value.set(id));
    let _ = named(&host, "[role=radio]", "Mil-spec").focus();
    press("Home").await;
    assert_eq!(value.get_untracked(), "c");
    press("ArrowRight").await;
    assert_eq!(value.get_untracked(), "a");
    let consumer = named(&host, "[role=radio]", "Consumer");
    assert_eq!(focused(), Some(consumer));
    press("ArrowUp").await;
    assert_eq!(value.get_untracked(), "c");
}

#[wasm_bindgen_test]
async fn the_finder_controls_render_as_react_does() {
    let host = mount(|| {
        view! {
            <TradeUpFinderControls
                stat_trak=TradeUpStatTrakFilter::All
                on_stat_trak_change=|_| ()
                include_storage=false
                on_include_storage_change=|_| ()
            />
        }
    })
    .await;
    Golden::new(GOLDEN).assert("finder controls", &host);
    named(&host, "section", TITLE);
}

#[wasm_bindgen_test]
async fn the_finder_controls_report_each_choice() {
    let stat_trak = RwSignal::new(TradeUpStatTrakFilter::All);
    let include_storage = RwSignal::new(false);
    let host = mount(move || {
        view! {
            <TradeUpFinderControls
                stat_trak=stat_trak
                on_stat_trak_change=move |filter| stat_trak.set(filter)
                include_storage=include_storage
                on_include_storage_change=move |include| include_storage.set(include)
            />
        }
    })
    .await;
    let checkbox = named(&host, "input", INCLUDE_STORAGE);
    click(&checkbox).await;
    assert!(include_storage.get_untracked());
    assert!(checkbox.unchecked_into::<HtmlInputElement>().checked());
    click(&named(&host, "[role=combobox]", STAT_TRAK_LABEL)).await;
    click(&named(&host, "[role=option]", "StatTrak only")).await;
    assert_eq!(stat_trak.get_untracked(), TradeUpStatTrakFilter::StatTrak);
}

//! `tiers-help.test.tsx`, ported.

use crate::support::{button, click, exists, find, focused, mount, press};
use leptos::prelude::*;
use oi_core::copy::items::tiers_help::{TITLE, TRIGGER};
use oi_web::components::tiers_help::TiersHelp;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

fn is_open(host: &HtmlElement) -> bool {
    let trigger = button(host, TRIGGER);
    let expanded = trigger.get_attribute("aria-expanded").unwrap() == "true";
    assert_eq!(expanded, exists(host, "section"));
    expanded
}

#[wasm_bindgen_test]
async fn the_button_opens_and_closes_the_panel() {
    let host = mount(|| view! { <TiersHelp /> }).await;
    assert!(!is_open(&host));
    click(&button(&host, TRIGGER)).await;
    assert!(is_open(&host));
    assert_eq!(find(&host, "h2, h3").text_content().unwrap(), TITLE);
    click(&button(&host, TRIGGER)).await;
    assert!(!is_open(&host));
}

#[wasm_bindgen_test]
async fn escape_closes_it_and_returns_the_focus() {
    let host = mount(|| view! { <TiersHelp /> }).await;
    let trigger = button(&host, TRIGGER);
    click(&trigger).await;
    press("Escape").await;
    assert!(!is_open(&host));
    assert_eq!(focused().unwrap(), trigger);
}

#[wasm_bindgen_test]
async fn a_press_outside_closes_it() {
    let host = mount(|| {
        view! {
            <button type="button">"outside"</button>
            <TiersHelp />
        }
    })
    .await;
    click(&button(&host, TRIGGER)).await;
    click(&find(&host, "section")).await;
    assert!(is_open(&host));
    click(&button(&host, "outside")).await;
    assert!(!is_open(&host));
}

//! `offer-panel.test.tsx`, ported. Passing over an offer cannot be undone, so on top of that: one
//! confirmed click asks for one offer, whatever is clicked while Steam answers.

use crate::sample_pages::{sample, server};
use crate::support::fixtures::STEAM_ID_A;
use crate::support::{
    FakeApi, Gate, Reply, all, button, click, exists, find, focused, mount, press, settle,
    shows_text, text_of, until,
};
use leptos::prelude::*;
use oi_core::settings::config::Currency;
use oi_web::components::offer_panel::OfferPanel;
use oi_web::stores::update_settings;
use serde_json::json;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

const OFFER: &str = "/api/terminals/offer";
const NEXT_OFFER: &str = "/api/terminals/next-offer";
const NEXT: &str = "Next offer…";
const CONFIRM: &str = "Show next offer";
const WORKING: &str = "Asking Steam…";

macro_rules! mount_panel {
    () => {
        mount_panel!("t1")
    };
    ($terminal:expr) => {{
        let host = mount(move || {
            view! { <OfferPanel terminal_id=$terminal account_id=STEAM_ID_A /> }
        })
        .await;
        until(|| !shows_text(&host, "Asking Steam for the offer…")).await;
        host
    }};
}

async fn open_and_acknowledge(host: &HtmlElement) {
    click(&button(host, NEXT)).await;
    click(&find(host, "dialog input")).await;
}

fn has_next(host: &HtmlElement) -> bool {
    all(host, "button")
        .iter()
        .any(|button| text_of(button) == NEXT)
}

#[wasm_bindgen_test]
async fn it_asks_steam_for_the_offer_of_this_terminal_and_account() {
    let api = server(&[(OFFER, "offer")]);
    let host = mount_panel!();
    assert!(shows_text(&host, "Redline"));
    let calls = api.calls();
    assert_eq!(calls.len(), 1);
    assert!(calls[0].path.starts_with("/api/terminals/offer?currency="));
    assert_eq!(calls[0].method, "POST");
    assert_eq!(
        calls[0].body,
        Some(json!({ "accountId": STEAM_ID_A, "id": "t1" }))
    );
}

#[wasm_bindgen_test]
async fn there_is_a_next_button_only_while_more_may_come() {
    let _api = server(&[(OFFER, "offer")]);
    let host = mount_panel!();
    assert!(has_next(&host));
    let _api = server(&[(OFFER, "finalOffer")]);
    let host = mount_panel!();
    assert!(shows_text(&host, "Final offer"));
    assert!(!has_next(&host));
}

#[wasm_bindgen_test]
async fn a_failed_request_shows_the_error() {
    let api = FakeApi::install();
    api.respond(OFFER, |_| {
        Reply::status(500, json!({ "error": "steam down" }))
    });
    let host = mount_panel!();
    assert_eq!(text_of(&find(&host, "[role=alert]")), "steam down");
    // It is not asked again by itself.
    assert_eq!(api.calls().len(), 1);
}

#[wasm_bindgen_test]
async fn the_next_offer_needs_confirmation_and_the_previous_one_is_remembered() {
    let api = server(&[(OFFER, "offer"), (NEXT_OFFER, "finalOffer")]);
    let host = mount_panel!();
    click(&button(&host, NEXT)).await;
    assert!(exists(&host, "dialog:modal"));
    let confirm = button(&host, CONFIRM);
    assert!(confirm.has_attribute("disabled"));
    click(&confirm).await;
    assert!(api.calls_to(NEXT_OFFER).is_empty());
    click(&find(&host, "dialog input")).await;
    click(&confirm).await;
    until(|| shows_text(&host, "Karambit")).await;
    let calls = api.calls_to(NEXT_OFFER);
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].body,
        Some(json!({ "accountId": STEAM_ID_A, "id": "t1" }))
    );
    until(|| shows_text(&host, "Earlier offers (seen this session)")).await;
    assert!(shows_text(&host, "AK-47 | Redline"));
    until(|| !exists(&host, "dialog[open]")).await;
}

#[wasm_bindgen_test]
async fn a_confirmed_click_asks_for_one_offer_however_often_it_is_repeated() {
    let api = server(&[(OFFER, "offer")]);
    let gate = Gate::new();
    let held = gate.clone();
    api.respond(NEXT_OFFER, move |_| {
        Reply::json(sample("worseOffer")).after(&held)
    });
    let host = mount_panel!();
    open_and_acknowledge(&host).await;
    let confirm = button(&host, CONFIRM);
    confirm.focus().unwrap();
    // Twice before anything can be drawn, as an impatient double click.
    confirm.click();
    confirm.click();
    settle().await;
    assert_eq!(api.calls_to(NEXT_OFFER).len(), 1);
    assert_eq!(text_of(&confirm), WORKING);
    assert_eq!(
        confirm.get_attribute("aria-disabled").as_deref(),
        Some("true")
    );
    assert!(button(&host, "Cancel").has_attribute("disabled"));
    assert_eq!(focused(), Some(confirm.clone()));
    press("Enter").await;
    click(&confirm).await;
    assert_eq!(api.calls_to(NEXT_OFFER).len(), 1);
    gate.open().await;
    until(|| !exists(&host, "dialog[open]")).await;
    assert_eq!(api.calls_to(NEXT_OFFER).len(), 1);
    // The next one is a decision of its own: the tick is gone, and focus is back on the button.
    assert_eq!(focused(), Some(button(&host, NEXT)));
    click(&button(&host, NEXT)).await;
    assert!(button(&host, CONFIRM).has_attribute("disabled"));
}

#[wasm_bindgen_test]
async fn a_next_offer_that_fails_keeps_the_one_on_the_table() {
    let api = server(&[(OFFER, "offer"), (NEXT_OFFER, crate::sample_pages::BROKEN)]);
    let host = mount_panel!();
    open_and_acknowledge(&host).await;
    click(&button(&host, CONFIRM)).await;
    until(|| exists(&host, "dialog [role=alert]")).await;
    assert_eq!(text_of(&find(&host, "dialog [role=alert]")), "boom");
    assert!(shows_text(&host, "Redline"));
    assert!(!shows_text(&host, "Earlier offers"));
    assert_eq!(api.calls_to(NEXT_OFFER).len(), 1);
}

#[wasm_bindgen_test]
async fn a_new_terminal_or_currency_asks_again() {
    let api = server(&[(OFFER, "offer")]);
    let terminal = RwSignal::new("t1".to_owned());
    let _host = mount_panel!(terminal);
    terminal.set("t2".to_owned());
    until(|| api.calls().len() == 2).await;
    assert_eq!(
        api.calls()[1].body,
        Some(json!({ "accountId": STEAM_ID_A, "id": "t2" }))
    );
    update_settings(|settings| settings.currency = Currency::Eur);
    until(|| api.calls().len() == 3).await;
    assert!(api.calls()[2].path.contains("currency=EUR"));
}

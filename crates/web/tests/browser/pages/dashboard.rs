use super::{ALERT, DASHBOARD_API, REGION, serve, signed_in};
use crate::dashboard::samples::dashboard;
use crate::support::fixtures::STEAM_ID_A;
use crate::support::{
    FakeApi, Gate, Reply, button, click, exists, find, focused, mount_at, settle, shows_text,
    text_of, until,
};
use oi_core::settings::config::Currency;
use oi_core::settings::types::Settings;
use oi_web::dom::now_ms;
use oi_web::routes::DashboardPage;
use oi_web::stores::update_settings;
use serde_json::json;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen_test::wasm_bindgen_test;

const REFRESH_API: &str = "/api/refresh";
const REFRESH: &str = "Refresh Alpha";
const MINUTE_MS: i64 = 60_000;

#[wasm_bindgen_test]
async fn refreshing_asks_the_server_and_reports_the_failure() {
    let api = FakeApi::install();
    let gate = Gate::new();
    let held = gate.clone();
    serve(&api, DASHBOARD_API, dashboard("full"));
    api.respond(REFRESH_API, move |_| {
        Reply::status(400, json!({ "error": "Prices are down." })).after(&held)
    });
    let host = mount_at("/", DashboardPage).await;
    // Nobody is signed in yet.
    let refresh = button(&host, "Refresh all accounts");
    assert!(refresh.has_attribute("disabled"));
    api.push(&signed_in(1, false)).await;
    until(|| exists(&host, REGION)).await;
    assert_eq!(button(&host, REFRESH), refresh);
    assert!(!refresh.has_attribute("disabled"));
    assert_eq!(text_of(&refresh), "Refresh");
    click(&refresh).await;
    assert!(refresh.has_attribute("disabled"));
    assert_eq!(text_of(&refresh), "Refreshing…");
    assert!(exists(&refresh, "svg.motion-safe\\:animate-spin"));
    gate.open().await;
    assert_eq!(
        text_of(&find(&host, ALERT)),
        "Refresh failed. Alpha: Prices are down."
    );
    assert!(!refresh.has_attribute("disabled"));
    let [call] = &api.calls_to(REFRESH_API)[..] else {
        panic!("one request for one account");
    };
    assert_eq!(call.method, "POST");
    assert_eq!(call.body, Some(json!({ "accountId": STEAM_ID_A })));
    // The figures stay while a refresh fails.
    assert!(exists(&host, REGION));
}

#[wasm_bindgen_test]
async fn no_refresh_while_units_load() {
    let api = FakeApi::install();
    serve(&api, DASHBOARD_API, dashboard("partial"));
    let host = mount_at("/", DashboardPage).await;
    api.push(&signed_in(1, true)).await;
    until(|| exists(&host, REGION)).await;
    assert!(button(&host, REFRESH).has_attribute("disabled"));
    api.push(&signed_in(2, false)).await;
    assert!(!button(&host, REFRESH).has_attribute("disabled"));
    assert!(!shows_text(&host, "Loading storage units"));
}

#[wasm_bindgen_test]
async fn a_new_revision_brings_new_numbers_and_keeps_the_page() {
    let api = FakeApi::install();
    let value = Rc::new(Cell::new(1402.75));
    let served = Rc::clone(&value);
    api.respond(DASHBOARD_API, move |_| {
        let mut body = dashboard("full");
        body.totals.value = served.get();
        body.price_updated_at = Some(now_ms() - 5 * MINUTE_MS - MINUTE_MS / 2);
        Reply::json(json!(body))
    });
    let host = mount_at("/", DashboardPage).await;
    api.push(&signed_in(1, false)).await;
    until(|| shows_text(&host, "$1,402.75")).await;
    assert!(shows_text(
        &host,
        "Prices updated 5 minutes ago from Buff163"
    ));
    let (region, tab) = (find(&host, REGION), button_tab(&host));
    click(&tab).await;
    value.set(2000.5);
    api.push(&signed_in(2, false)).await;
    until(|| shows_text(&host, "$2,000.50")).await;
    assert_eq!(find(&host, REGION), region);
    assert_eq!(tab.get_attribute("aria-selected").as_deref(), Some("true"));
}

fn button_tab(host: &web_sys::HtmlElement) -> web_sys::HtmlElement {
    crate::support::named(host, "[role=tab]", "Rarity")
}

#[wasm_bindgen_test]
async fn another_currency_asks_again_and_is_shown() {
    let api = FakeApi::install();
    serve(&api, DASHBOARD_API, dashboard("full"));
    let host = mount_at("/", DashboardPage).await;
    api.push(&signed_in(1, false)).await;
    until(|| exists(&host, REGION)).await;
    let usual = format!("/api/dashboard?currency=USD&marketplace=buff163&account={STEAM_ID_A}");
    assert_eq!(api.calls_to(DASHBOARD_API)[0].path, usual);
    update_settings(|settings: &mut Settings| settings.currency = Currency::Eur);
    until(|| api.calls_to(DASHBOARD_API).len() == 2).await;
    settle().await;
    assert_eq!(
        api.calls_to(DASHBOARD_API)[1].path,
        usual.replace("USD", "EUR")
    );
    assert!(shows_text(&host, "€1,402.75"));
}

#[wasm_bindgen_test]
async fn a_retry_that_works_puts_the_focus_on_the_heading() {
    let api = FakeApi::install();
    let fails = Rc::new(Cell::new(true));
    let failing = Rc::clone(&fails);
    api.respond(DASHBOARD_API, move |_| {
        if failing.get() {
            Reply::status(400, json!({ "error": "no" }))
        } else {
            Reply::json(json!(dashboard("full")))
        }
    });
    let host = mount_at("/", DashboardPage).await;
    api.push(&signed_in(1, false)).await;
    until(|| exists(&host, ALERT)).await;
    fails.set(false);
    let retry = button(&host, "Try again");
    retry.focus().unwrap();
    click(&retry).await;
    until(|| exists(&host, REGION)).await;
    assert!(!exists(&host, ALERT));
    assert_eq!(
        focused().map(|heading| text_of(&heading)).as_deref(),
        Some("Dashboard")
    );
}

//! Every case of `tools/goldens/pages.cases.tsx`, drawn by the Rust pages.

use super::{ALERT, CASES_API, DASHBOARD_API, LOADING, REGION, serve, signed_in};
use crate::dashboard::samples::dashboard;
use crate::items::samples::OutOfSight;
use crate::opening_stats::samples::response;
use crate::support::{
    FakeApi, Gate, Golden, Reply, all, click, exists, find, mount_at, sleep, text_of, until,
};
use leptos::prelude::*;
use oi_web::routes::{CasesPage, DashboardPage};
use serde_json::json;
use std::time::Duration;
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/pages.json");
/// Long enough for a resize observer to report.
const LAID_OUT: Duration = Duration::from_millis(100);
const TRADE_UPS: &str = "Trade-ups";

#[derive(Clone, Copy)]
enum Page {
    Dashboard,
    Cases,
}

/// Draws the page for an account, waits until it `shows` something, presses the pill if there is
/// one to press, and compares the page with the case.
async fn same_dom(api: FakeApi, page: Page, name: &str, shows: &str, press: Option<&str>) {
    let units_loading = name == "dashboard with units loading";
    let _far_below = OutOfSight::new();
    let host = mount_at("/", move || {
        let content = match page {
            Page::Dashboard => view! { <DashboardPage /> }.into_any(),
            Page::Cases => view! { <CasesPage /> }.into_any(),
        };
        view! { <div style="width: 1280px">{content}</div> }
    })
    .await;
    api.push(&signed_in(1, units_loading)).await;
    until(|| exists(&host, shows)).await;
    if let Some(press) = press {
        let pills = all(&host, "button");
        let pill = pills.iter().find(|pill| text_of(pill).starts_with(press));
        click(pill.unwrap()).await;
    }
    sleep(LAID_OUT).await;
    Golden::new(GOLDEN).assert(name, &find(&host, "div"));
}

/// A server that never answers.
fn silent(path: &str) -> FakeApi {
    let api = FakeApi::install();
    let never = Gate::new();
    api.respond(path, move |_| Reply::json(json!({})).after(&never));
    api
}

fn refusing(path: &str) -> FakeApi {
    let api = FakeApi::install();
    api.respond(path, |_| {
        Reply::status(400, json!({ "error": "No prices today." }))
    });
    api
}

fn dashboard_of(name: &str) -> FakeApi {
    let api = FakeApi::install();
    serve(&api, DASHBOARD_API, dashboard(name));
    api
}

fn cases_of(name: &str) -> FakeApi {
    let api = FakeApi::install();
    serve(&api, CASES_API, response(name));
    api
}

#[wasm_bindgen_test]
async fn dashboards() {
    let page = Page::Dashboard;
    same_dom(
        silent(DASHBOARD_API),
        page,
        "dashboard loading",
        LOADING,
        None,
    )
    .await;
    same_dom(
        refusing(DASHBOARD_API),
        page,
        "dashboard failed",
        ALERT,
        None,
    )
    .await;
    same_dom(
        dashboard_of("empty"),
        page,
        "dashboard of nothing",
        REGION,
        None,
    )
    .await;
    let partial = dashboard_of("partial");
    same_dom(partial, page, "dashboard with units loading", REGION, None).await;
    same_dom(dashboard_of("full"), page, "dashboard", REGION, None).await;
}

#[wasm_bindgen_test]
async fn cases() {
    let page = Page::Cases;
    same_dom(silent(CASES_API), page, "cases loading", LOADING, None).await;
    same_dom(refusing(CASES_API), page, "cases failed", ALERT, None).await;
    same_dom(
        cases_of("neverSynced"),
        page,
        "cases never synced",
        REGION,
        None,
    )
    .await;
    same_dom(
        cases_of("firstSync"),
        page,
        "cases in the first sync",
        REGION,
        None,
    )
    .await;
    same_dom(cases_of("noGold"), page, "cases", REGION, None).await;
}

#[wasm_bindgen_test]
async fn cases_of_another_kind() {
    let page = Page::Cases;
    let api = cases_of("noGold");
    serve(&api, "/api/cases?kind=tradeUp", response("tradeUp"));
    same_dom(api, page, "cases of trade-ups", REGION, Some(TRADE_UPS)).await;
    // The answer stays the one for cases.
    let waiting = "cases waiting for another kind";
    same_dom(cases_of("noGold"), page, waiting, REGION, Some(TRADE_UPS)).await;
}

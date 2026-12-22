//! The dashboard's cases of `tools/goldens/pages.cases.tsx`, drawn by the Rust page.

use super::{ALERT, DASHBOARD_API, LOADING, REGION, serve, signed_in};
use crate::dashboard::samples::dashboard;
use crate::items::samples::OutOfSight;
use crate::support::{FakeApi, Gate, Golden, Reply, exists, find, mount_at, sleep, until};
use leptos::prelude::*;
use oi_web::routes::DashboardPage;
use serde_json::json;
use std::time::Duration;
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/pages.json");
/// Long enough for a resize observer to report.
const LAID_OUT: Duration = Duration::from_millis(100);

/// Draws the page for an account, waits until it `shows` something and compares the page with the case.
async fn same_dom(api: FakeApi, name: &str, shows: &str) {
    let units_loading = name == "dashboard with units loading";
    let _far_below = OutOfSight::new();
    let host = mount_at("/", move || {
        view! {
            <div style="width: 1280px">
                <DashboardPage />
            </div>
        }
    })
    .await;
    api.push(&signed_in(1, units_loading)).await;
    until(|| exists(&host, shows)).await;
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

#[wasm_bindgen_test]
async fn dashboards() {
    same_dom(silent(DASHBOARD_API), "dashboard loading", LOADING).await;
    same_dom(refusing(DASHBOARD_API), "dashboard failed", ALERT).await;
    same_dom(dashboard_of("empty"), "dashboard of nothing", REGION).await;
    let partial = dashboard_of("partial");
    same_dom(partial, "dashboard with units loading", REGION).await;
    same_dom(dashboard_of("full"), "dashboard", REGION).await;
}

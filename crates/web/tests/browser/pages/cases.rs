use super::{ALERT, CASES_API, LOADING, REGION, serve, signed_in};
use crate::opening_stats::samples::response;
use crate::support::fixtures::STEAM_ID_A;
use crate::support::{
    FakeApi, Gate, Mounted, Reply, all, button, click, exists, find, mount_at, shows_text, sleep,
    text_of, until,
};
use leptos::tachys::view::Mountable;
use oi_core::cases::config::POLL_INTERVAL;
use oi_web::routes::CasesPage;
use serde_json::json;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::Element;

const SYNC_API: &str = "/api/cases/sync";
const TRADE_UPS_API: &str = "/api/cases?kind=tradeUp";
/// Room for a poll's answer to arrive.
const MARGIN: Duration = Duration::from_millis(700);

async fn opened(api: &FakeApi) -> Mounted<impl Mountable + use<>> {
    let host = mount_at("/cases", CasesPage).await;
    api.push(&signed_in(1, false)).await;
    until(|| exists(&host, REGION)).await;
    host
}

#[wasm_bindgen_test]
async fn syncing_asks_for_the_account_and_then_loads_again() {
    let api = FakeApi::install();
    let gate = Gate::new();
    let held = gate.clone();
    serve(&api, CASES_API, response("neverSynced"));
    api.respond(SYNC_API, move |_| Reply::json(json!({})).after(&held));
    let host = opened(&api).await;
    let first = format!("/api/cases?kind=case&account={STEAM_ID_A}");
    assert_eq!(api.calls_to(CASES_API)[0].path, first);
    click(&button(&host, "Sync history")).await;
    let busy = button(&host, "Syncing");
    click(&busy).await;
    gate.open().await;
    let [call] = &api.calls_to(SYNC_API)[..] else {
        panic!("a press while one is on its way is ignored");
    };
    assert_eq!(call.method, "POST");
    assert_eq!(call.body, Some(json!({ "accountId": STEAM_ID_A })));
    button(&host, "Sync history");
    until(|| api.calls_to(CASES_API).len() == 2).await;
}

#[wasm_bindgen_test]
async fn a_sync_that_cannot_start_says_why() {
    let api = FakeApi::install();
    serve(&api, CASES_API, response("neverSynced"));
    api.respond(SYNC_API, |_| {
        Reply::status(409, json!({ "error": "Already syncing." }))
    });
    let host = opened(&api).await;
    click(&button(&host, "Sync history")).await;
    until(|| exists(&host, ALERT)).await;
    assert_eq!(text_of(&find(&host, ALERT)), "Already syncing.");
    button(&host, "Sync history");
    sleep(MARGIN).await;
    assert_eq!(api.calls_to(CASES_API).len(), 1);
}

#[wasm_bindgen_test]
async fn it_polls_while_a_sync_runs_and_keeps_the_page() {
    let api = FakeApi::install();
    let done = Rc::new(Cell::new(false));
    let finished = Rc::clone(&done);
    api.respond(CASES_API, move |_| {
        let mut body = response("noGold");
        if finished.get() {
            body.sync = response("neverSynced").sync;
            body.stats.total += 1;
        }
        Reply::json(json!(body))
    });
    let host = opened(&api).await;
    let list = find(&host, "ul");
    sleep(POLL_INTERVAL.mul_f32(0.6)).await;
    assert_eq!(api.calls_to(CASES_API).len(), 1);
    done.set(true);
    until(|| shows_text(&host, "1,413")).await;
    assert_eq!(api.calls_to(CASES_API).len(), 2);
    assert!(list.is_connected());
    sleep(POLL_INTERVAL + MARGIN).await;
    assert_eq!(api.calls_to(CASES_API).len(), 2);
}

#[wasm_bindgen_test]
async fn another_kind_shows_a_placeholder_until_its_figures_arrive() {
    let api = FakeApi::install();
    let gate = Gate::new();
    let held = gate.clone();
    serve(&api, CASES_API, response("neverSynced"));
    api.respond(TRADE_UPS_API, move |_| {
        Reply::json(json!(response("tradeUp"))).after(&held)
    });
    let host = opened(&api).await;
    let empty = "No case openings found in your history yet.";
    assert!(shows_text(&host, empty));
    click(&button(&host, "Trade-ups 0")).await;
    assert!(exists(&host, LOADING));
    assert!(!shows_text(&host, empty));
    gate.open().await;
    until(|| !exists(&host, LOADING)).await;
    assert!(shows_text(&host, "Trade-ups crafted"));
    assert!(!shows_text(&host, "Your drops vs case odds"));
    // Trade-ups come from no case, so that list is left out.
    assert_eq!(all(&host, "h2").len(), 5);
}

#[wasm_bindgen_test]
async fn months_are_drawn_and_a_pale_rarity_is_darkened_for_a_light_card() {
    let api = FakeApi::install();
    let mut body = response("case");
    body.sync = response("firstSync").sync;
    serve(&api, CASES_API, body);
    let host = opened(&api).await;
    let circles = host.query_selector_all("circle").unwrap();
    // One a rarity, and one for the 19 openings without any.
    assert_eq!(circles.length(), 6);
    let color = |index| {
        let circle: Element = circles.get(index).unwrap().unchecked_into();
        circle.get_attribute("style").unwrap()
    };
    assert!(!color(0).contains("light-dark("), "{}", color(0));
    let gold = "light-dark(rgb(170, 142, 0), rgb(255, 215, 0))";
    assert!(color(4).contains(gold), "{}", color(4));
    let bars = all(&host, "[style*='height: max(']");
    assert_eq!(bars.len(), 3);
}

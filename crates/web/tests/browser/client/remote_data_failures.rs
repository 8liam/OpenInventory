//! What a failed load does: errors, retries, and old data that says it is old.

use super::{Probe, REVISION_FETCHED};
use crate::support::{
    FakeApi, Gate, Reply, button, click, exists, find, focused, mount, settle, sleep, text_of,
    until,
};
use leptos::prelude::*;
use oi_web::client::{
    Remote, RemoteStatus, use_remote_data, use_restore_focus_on_recovery, use_stale_data,
};
use oi_web::components::load_error::LoadError;
use oi_web::components::page_header::PageHeader;
use serde_json::json;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

/// Longer than the first automatic retry takes: its own wait, then that of any refetch.
const RETRIED: Duration = Duration::from_millis(2_900);

fn shown(host: &HtmlElement) -> String {
    text_of(&find(host, "p"))
}

/// Answers every request with the reply in the cell.
fn answer_with(api: &FakeApi, first: Reply) -> Rc<RefCell<Reply>> {
    let reply = Rc::new(RefCell::new(first));
    let answer = Rc::clone(&reply);
    api.respond("/api/", move |_| answer.borrow().clone());
    reply
}

/// The stale loads, one `message` per line, with a button that refreshes them.
#[component]
fn Banner() -> impl IntoView {
    let stale = use_stale_data();
    let refresh = move |_| {
        for load in stale.get_untracked().stale_loads {
            load.refresh.run(());
        }
    };
    let messages = move || {
        let stale = stale.read();
        let messages = stale.stale_loads.iter().map(|load| load.message.clone());
        messages.collect::<Vec<_>>().join("\n")
    };
    view! { <aside on:click=refresh>{messages}</aside> }
}

fn banner(host: &HtmlElement) -> String {
    text_of(&find(host, "aside"))
}

#[wasm_bindgen_test]
async fn a_refused_request_is_an_error_with_the_servers_reason_and_is_not_retried() {
    let api = FakeApi::install();
    answer_with(
        &api,
        Reply::status(400, json!({ "error": "No such rarity" })),
    );
    let host = mount(|| Probe::at("/api/refused").render()).await;
    until(|| shown(&host) == "error: No such rarity").await;
    sleep(RETRIED).await;
    assert_eq!(api.calls().len(), 1);
}

#[wasm_bindgen_test]
async fn a_server_fault_is_retried_until_the_server_is_back() {
    let api = FakeApi::install();
    let reply = answer_with(&api, Reply::text(502, "<h1>Bad gateway</h1>"));
    let host = mount(|| Probe::at("/api/fault").render()).await;
    until(|| shown(&host) == "error: Request failed (502)").await;
    *reply.borrow_mut() = Reply::json(json!("v1"));
    sleep(RETRIED).await;
    assert_eq!(shown(&host), "v1");
    assert_eq!(api.calls().len(), 2);
}

#[wasm_bindgen_test]
async fn a_page_that_is_gone_does_not_retry() {
    let api = FakeApi::install();
    answer_with(&api, Reply::offline());
    let mut host = mount(|| Probe::at("/api/fault").render()).await;
    until(|| shown(&host) == "error: Failed to fetch").await;
    host.unmount();
    sleep(RETRIED).await;
    assert_eq!(api.calls().len(), 1);
}

#[wasm_bindgen_test]
async fn an_answer_that_is_not_json_is_an_error() {
    let api = FakeApi::install();
    answer_with(&api, Reply::text(200, "<!doctype html>"));
    let host = mount(|| Probe::at("/api/html").render()).await;
    until(|| shown(&host).starts_with("error: ")).await;
    // The browser's words, as the TypeScript app showed them.
    assert!(
        shown(&host).contains("is not valid JSON"),
        "{}",
        shown(&host)
    );
}

#[wasm_bindgen_test]
async fn retry_keeps_the_error_up_until_the_answer_is_in() {
    let api = FakeApi::install();
    let reply = answer_with(&api, Reply::status(400, json!({ "error": "no" })));
    let host = mount(|| Probe::at("/api/retry").render()).await;
    until(|| shown(&host) == "error: no").await;
    let gate = Gate::new();
    *reply.borrow_mut() = Reply::status(400, json!({ "error": "still no" })).after(&gate);
    click(&button(&host, "retry")).await;
    assert_eq!(shown(&host), "retrying: no");
    until(|| api.calls().len() == 2).await;
    gate.open().await;
    assert_eq!(shown(&host), "error: still no");
    *reply.borrow_mut() = Reply::json(json!("v1"));
    click(&button(&host, "retry")).await;
    until(|| shown(&host) == "v1").await;
}

#[wasm_bindgen_test]
async fn a_failed_refresh_keeps_the_data_and_reports_it_stale_until_it_recovers() {
    let api = FakeApi::install();
    let reply = answer_with(&api, Reply::json(json!("v1")));
    let probe = Probe::at("/api/stale");
    let mut host = mount(move || view! { {probe.render()} <Banner /> }).await;
    until(|| shown(&host) == "v1").await;
    *reply.borrow_mut() = Reply::status(400, json!({ "error": "busy" }));
    probe.revision.set(2);
    sleep(REVISION_FETCHED).await;
    assert_eq!(shown(&host), "v1");
    assert_eq!(banner(&host), "busy");
    *reply.borrow_mut() = Reply::json(json!("v2"));
    click(&find(&host, "aside")).await;
    // The banner's own retry does not blank the page.
    assert_ne!(shown(&host), "loading");
    until(|| shown(&host) == "v2").await;
    assert_eq!(banner(&host), "");

    // A stale page that goes away takes its report with it.
    *reply.borrow_mut() = Reply::status(400, json!({ "error": "busy" }));
    probe.revision.set(3);
    sleep(REVISION_FETCHED).await;
    assert_eq!(banner(&host), "busy");
    host.unmount();
    let host = mount(Banner).await;
    assert_eq!(banner(&host), "");
}

#[wasm_bindgen_test]
async fn a_cached_page_that_cannot_be_refreshed_is_stale_not_broken() {
    let api = FakeApi::install();
    let reply = answer_with(&api, Reply::json(json!("v1")));
    let mut host = mount(|| Probe::at("/api/cached").render()).await;
    until(|| shown(&host) == "v1").await;
    host.unmount();
    *reply.borrow_mut() = Reply::status(400, json!({ "error": "busy" }));
    let host = mount(|| view! { {Probe::at("/api/cached").render()} <Banner /> }).await;
    until(|| banner(&host) == "busy").await;
    assert_eq!(shown(&host), "v1");
}

#[component]
fn Page() -> impl IntoView {
    let remote: Remote<String> = use_remote_data(
        Signal::stored(Some("/api/page".to_owned())),
        Signal::stored(1),
    );
    use_restore_focus_on_recovery(remote.status());
    let content = move || match remote.status().get() {
        RemoteStatus::Loading => view! { <p>"loading"</p> }.into_any(),
        RemoteStatus::Error => view! {
            <LoadError
                message=remote.message()
                on_retry=remote.retry()
                retrying=remote.retrying()
            />
        }
        .into_any(),
        RemoteStatus::Ready => {
            view! { <p>{move || remote.ready().get().map(|text| text.to_string())}</p> }.into_any()
        }
    };
    view! {
        <PageHeader title="Items" />
        <input />
        {content}
    }
}

#[wasm_bindgen_test]
async fn focus_goes_to_the_heading_when_the_focused_retry_disappears() {
    let api = FakeApi::install();
    let reply = answer_with(&api, Reply::status(400, json!({ "error": "no" })));
    let host = mount(Page).await;
    until(|| exists(&host, "[role=alert]")).await;
    let retry = button(&host, "Try again");
    let gate = Gate::new();
    *reply.borrow_mut() = Reply::json(json!("v1")).after(&gate);
    click(&retry).await;
    // The same button, still focused, for as long as the retry runs.
    assert_eq!(focused(), Some(retry.clone()));
    assert_eq!(text_of(&retry), "Retrying…");
    until(|| api.calls().len() == 2).await;
    gate.open().await;
    assert!(!exists(&host, "[role=alert]"));
    assert_eq!(focused(), Some(find(&host, "h1")));
}

#[wasm_bindgen_test]
async fn focus_the_user_moved_elsewhere_stays_there() {
    let api = FakeApi::install();
    let reply = answer_with(&api, Reply::status(400, json!({ "error": "no" })));
    let host = mount(Page).await;
    until(|| exists(&host, "[role=alert]")).await;
    let gate = Gate::new();
    *reply.borrow_mut() = Reply::json(json!("v1")).after(&gate);
    click(&button(&host, "Try again")).await;
    click(&find(&host, "input")).await;
    until(|| api.calls().len() == 2).await;
    gate.open().await;
    settle().await;
    assert!(!exists(&host, "[role=alert]"));
    assert_eq!(focused(), Some(find(&host, "input")));
}

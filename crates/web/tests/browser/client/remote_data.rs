//! `storage.client.test.tsx`, ported, and the races around it.

use super::{Probe, REVISION_FETCHED};
use crate::support::fixtures::app_snapshot;
use crate::support::{FakeApi, Gate, Reply, find, mount, settle, sleep, text_of, until};
use leptos::prelude::*;
use oi_web::client::{PreviousPath, use_app_snapshot};
use serde_json::json;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::js_sys::{Object, Reflect};
use web_sys::{Event, HtmlElement};

fn shown(host: &HtmlElement) -> String {
    text_of(&find(host, "p"))
}

/// Makes the page look hidden or visible, until dropped.
struct Visibility(
    Rc<Cell<bool>>,
    #[expect(dead_code)] Closure<dyn Fn() -> String>,
);

impl Visibility {
    fn control() -> Self {
        let visible = Rc::new(Cell::new(true));
        let read = Rc::clone(&visible);
        let get = Closure::<dyn Fn() -> String>::new(move || {
            if read.get() { "visible" } else { "hidden" }.to_owned()
        });
        let property = Object::new();
        Reflect::set(&property, &"configurable".into(), &true.into()).unwrap();
        Reflect::set(&property, &"get".into(), get.as_ref()).unwrap();
        Object::define_property(&document(), &"visibilityState".into(), &property);
        Self(visible, get)
    }

    async fn set(&self, visible: bool) {
        self.0.set(visible);
        let changed = Event::new("visibilitychange").unwrap();
        document().dispatch_event(&changed).unwrap();
        settle().await;
    }
}

impl Drop for Visibility {
    fn drop(&mut self) {
        let document = document();
        Reflect::delete_property(
            document.unchecked_ref::<Object>(),
            &"visibilityState".into(),
        )
        .unwrap();
    }
}

/// Answers every request with the text in the cell.
fn answer_with(api: &FakeApi, first: &str) -> Rc<RefCell<String>> {
    let body = Rc::new(RefCell::new(first.to_owned()));
    let answer = Rc::clone(&body);
    api.respond("/api/", move |_| Reply::json(json!(*answer.borrow())));
    body
}

#[wasm_bindgen_test]
async fn a_refetch_cut_off_by_hiding_the_page_runs_again_when_it_returns() {
    let api = FakeApi::install();
    let body = answer_with(&api, "v1");
    let page = Visibility::control();
    let probe = Probe::at("/api/hidden");
    let host = mount(move || probe.render()).await;
    until(|| shown(&host) == "v1").await;
    *body.borrow_mut() = "v2".to_owned();
    probe.revision.set(2);
    settle().await;
    page.set(false).await;
    // Hidden, nothing is fetched however long it takes.
    sleep(REVISION_FETCHED).await;
    assert_eq!(api.calls().len(), 1);
    page.set(true).await;
    until(|| shown(&host) == "v2").await;
    // It is up to date now, so looking away and back again fetches nothing.
    page.set(false).await;
    page.set(true).await;
    sleep(REVISION_FETCHED).await;
    assert_eq!(api.calls().len(), 2);
}

#[wasm_bindgen_test]
async fn the_previous_paths_data_lingers_by_default() {
    let api = FakeApi::install();
    answer_with(&api, "v1");
    api.respond("/api/linger?a=2", |_| {
        Reply::json(json!("v2")).after(&Gate::new())
    });
    let probe = Probe::at("/api/linger?a=1");
    let host = mount(move || probe.render()).await;
    until(|| shown(&host) == "v1").await;
    probe.go_to("/api/linger?a=2");
    until(|| api.calls().len() == 2).await;
    assert_eq!(shown(&host), "v1");
}

#[wasm_bindgen_test]
async fn discarding_the_previous_path_shows_loading_for_another_path_not_for_a_refetch() {
    let api = FakeApi::install();
    answer_with(&api, "v1");
    api.respond("/api/strict?a=2", |_| {
        Reply::json(json!("v2")).after(&Gate::new())
    });
    let probe = Probe::at("/api/strict?a=1");
    let host = mount(move || probe.view(PreviousPath::Discard)).await;
    until(|| shown(&host) == "v1").await;
    probe.revision.set(2);
    settle().await;
    assert_eq!(shown(&host), "v1");
    probe.go_to("/api/strict?a=2");
    settle().await;
    assert_eq!(shown(&host), "loading");
}

#[wasm_bindgen_test]
async fn another_accounts_data_is_never_shown_under_this_one() {
    let api = FakeApi::install();
    answer_with(&api, "alpha's");
    api.respond("/api/items?account=b", |_| {
        Reply::json(json!("bravo's")).after(&Gate::new())
    });
    let probe = Probe::at("/api/items?account=a");
    let host = mount(move || probe.render()).await;
    until(|| shown(&host) == "alpha's").await;
    probe.go_to("/api/items?account=b");
    settle().await;
    assert_eq!(shown(&host), "loading");
}

#[wasm_bindgen_test]
async fn an_old_response_that_arrives_after_a_newer_request_is_dropped() {
    let api = FakeApi::install();
    let (old, new) = (Gate::new(), Gate::new());
    let (slow, fast) = (old.clone(), new.clone());
    api.respond("/api/race?a=1", move |_| {
        Reply::json(json!("old")).after(&slow)
    });
    api.respond("/api/race?a=2", move |_| {
        Reply::json(json!("new")).after(&fast)
    });
    let probe = Probe::at("/api/race?a=1");
    let host = mount(move || probe.render()).await;
    until(|| api.calls().len() == 1).await;
    probe.go_to("/api/race?a=2");
    until(|| api.calls().len() == 2).await;
    assert!(api.calls()[0].aborted());
    assert!(!api.calls()[1].aborted());
    new.open().await;
    assert_eq!(shown(&host), "new");
    old.open().await;
    assert_eq!(shown(&host), "new");
    // Going back asks again: what arrived too late was not kept either.
    probe.go_to("/api/race?a=1");
    until(|| api.calls().len() == 3).await;
}

#[wasm_bindgen_test]
async fn an_old_revision_that_arrives_after_a_newer_one_is_dropped() {
    let api = FakeApi::install();
    let gates = [Gate::new(), Gate::new()];
    let answers = gates.clone();
    let count = Cell::new(0);
    api.respond("/api/revision", move |_| {
        let index = count.replace(count.get() + 1);
        Reply::json(json!(format!("v{}", index + 1))).after(&answers[index])
    });
    let probe = Probe::at("/api/revision");
    let host = mount(move || probe.render()).await;
    until(|| api.calls().len() == 1).await;
    probe.revision.set(2);
    until(|| api.calls().len() == 2).await;
    gates[1].open().await;
    assert_eq!(shown(&host), "v2");
    gates[0].open().await;
    assert_eq!(shown(&host), "v2");
}

#[wasm_bindgen_test]
async fn unmounting_during_a_fetch_cancels_it() {
    let api = FakeApi::install();
    let gate = Gate::new();
    let held = gate.clone();
    api.respond("/api/gone", move |_| {
        Reply::json(json!("late")).after(&held)
    });
    let probe = Probe::at("/api/gone");
    let mut host = mount(move || probe.render()).await;
    until(|| api.calls().len() == 1).await;
    host.unmount();
    assert!(api.calls()[0].aborted());
    // The answer comes anyway. Reading a signal of the page by now would panic.
    gate.open().await;
    // Nor was it kept for the next visit.
    api.respond("/api/gone", |_| {
        Reply::json(json!("next")).after(&Gate::new())
    });
    let host = mount(move || Probe::at("/api/gone").render()).await;
    assert_eq!(shown(&host), "loading");
}

#[wasm_bindgen_test]
async fn a_burst_of_revisions_is_one_request() {
    let api = FakeApi::install();
    answer_with(&api, "v1");
    let probe = Probe::at("/api/burst");
    let host = mount(move || probe.render()).await;
    until(|| shown(&host) == "v1").await;
    for revision in 2..6 {
        probe.revision.set(revision);
        settle().await;
    }
    assert_eq!(api.calls().len(), 1);
    sleep(REVISION_FETCHED).await;
    assert_eq!(api.calls().len(), 2);
}

#[wasm_bindgen_test]
async fn a_page_visited_before_shows_its_data_at_once_and_fetches_it_again() {
    let api = FakeApi::install();
    let body = answer_with(&api, "v1");
    let mut host = mount(|| Probe::at("/api/again").render()).await;
    until(|| shown(&host) == "v1").await;
    host.unmount();
    *body.borrow_mut() = "v2".to_owned();
    let gate = Gate::new();
    let held = gate.clone();
    api.respond("/api/again", move |_| Reply::json(json!("v2")).after(&held));
    let host = mount(|| Probe::at("/api/again").render()).await;
    assert_eq!(shown(&host), "v1");
    until(|| api.calls().len() == 2).await;
    gate.open().await;
    assert_eq!(shown(&host), "v2");
}

#[wasm_bindgen_test]
async fn signing_out_of_every_account_empties_the_cache() {
    let api = FakeApi::install();
    answer_with(&api, "private");
    let mut host = mount(|| {
        let snapshot = use_app_snapshot();
        view! { <i>{move || snapshot.read().revision}</i> {Probe::at("/api/signed-out").render()} }
    })
    .await;
    until(|| shown(&host) == "private").await;
    api.push(&app_snapshot([])).await;
    host.unmount();
    api.respond("/api/signed-out", |_| {
        Reply::json(json!("next")).after(&Gate::new())
    });
    let host = mount(|| Probe::at("/api/signed-out").render()).await;
    assert_eq!(shown(&host), "loading");
}

#[wasm_bindgen_test]
async fn without_a_path_nothing_is_fetched_or_shown() {
    let api = FakeApi::install();
    answer_with(&api, "v1");
    let probe = Probe::at("/api/pathless");
    probe.path.set(None);
    let host = mount(move || probe.render()).await;
    sleep(REVISION_FETCHED).await;
    assert_eq!(shown(&host), "loading");
    assert!(api.calls().is_empty());
    probe.go_to("/api/pathless");
    until(|| shown(&host) == "v1").await;
    probe.path.set(None);
    settle().await;
    assert_eq!(shown(&host), "loading");
}

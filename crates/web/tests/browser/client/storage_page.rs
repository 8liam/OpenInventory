//! `storage-page.test.tsx`, as far as it is about loading. A unit is pending until a response
//! newer than the push that announced it is in, whatever that response says, and a failed
//! refetch ends the wait too. The page's own tests come with the page.

use super::REVISION_FETCHED;
use crate::support::fixtures::{STEAM_ID_A, account_state, app_snapshot, storage_snapshot};
use crate::support::{FakeApi, Reply, find, mount, sleep, text_of, until};
use leptos::prelude::*;
use oi_core::items::types::InventoryResponse;
use oi_core::storage::types::{AccountState, AppSnapshot, StorageSnapshot};
use oi_web::client::{
    Remote, use_remote_data, use_scoped_path, use_stale_data, use_storage_snapshot,
};
use serde_json::json;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

fn snapshot(revision: u64) -> AppSnapshot {
    app_snapshot([AccountState {
        snapshot: StorageSnapshot {
            revision,
            ..storage_snapshot()
        },
        ..account_state(STEAM_ID_A)
    }])
}

/// Counts the responses the page got, the way it tells a new answer from the old one.
#[component]
fn Page() -> impl IntoView {
    let storage = use_storage_snapshot();
    let revision = Memo::new(move |_| storage.read().revision);
    let path = use_scoped_path(Signal::stored("/api/items?currency=USD".to_owned()));
    let items: Remote<InventoryResponse> = use_remote_data(path, revision);
    let stale = use_stale_data();
    let responses = Memo::new(move |count: Option<&u32>| {
        count.copied().unwrap_or(0) + u32::from(items.ready().get().is_some())
    });
    view! {
        <p>
            {move || {
                format!("responses={} stale={}", responses.get(), stale.read().stale_loads.len())
            }}
        </p>
    }
}

fn shown(host: &HtmlElement) -> String {
    text_of(&find(host, "p"))
}

#[wasm_bindgen_test]
async fn a_refetch_that_says_the_same_is_still_a_new_answer() {
    let api = FakeApi::install();
    let fails = Rc::new(Cell::new(false));
    let failing = Rc::clone(&fails);
    api.respond("/api/items", move |_| {
        if failing.get() {
            Reply::status(400, json!({ "error": "no" }))
        } else {
            Reply::json(json!({ "items": [], "currency": "USD", "priceUpdatedAt": null }))
        }
    });
    let host = mount(Page).await;
    assert!(api.calls().is_empty());
    api.push(&snapshot(151)).await;
    until(|| shown(&host) == "responses=1 stale=0").await;
    assert_eq!(
        api.calls()[0].path,
        format!("/api/items?currency=USD&account={STEAM_ID_A}")
    );
    api.push(&snapshot(152)).await;
    assert_eq!(shown(&host), "responses=1 stale=0");
    sleep(REVISION_FETCHED).await;
    assert_eq!(shown(&host), "responses=2 stale=0");
    fails.set(true);
    api.push(&snapshot(153)).await;
    sleep(REVISION_FETCHED).await;
    assert_eq!(shown(&host), "responses=2 stale=1");
}

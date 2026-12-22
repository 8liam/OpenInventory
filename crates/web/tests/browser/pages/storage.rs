//! `storage-page.test.tsx`, ported.

use super::samples::{CSS, account, answer, named_item};
use crate::support::fixtures::{STEAM_ID_A, app_snapshot};
use crate::support::{
    FakeApi, Gate, Reply, button, click, exists, find, mount_at, settle, shows_text, until,
};
use leptos::prelude::*;
use oi_core::copy::storage as copy;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::storage::config::storage_api::ITEMS;
use oi_core::storage::types::{AppSnapshot, StorageUnit};
use oi_web::routes::StoragePage;
use oi_web::stores::VIEW_MODE;
use serde_json::json;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen_test::wasm_bindgen_test;

fn unit(id: &str, name: &str, loaded: bool) -> StorageUnit {
    StorageUnit {
        id: id.to_owned(),
        name: name.to_owned(),
        item_count: 1,
        loaded,
    }
}

fn snapshot(units: Vec<StorageUnit>, revision: u64) -> AppSnapshot {
    app_snapshot([account(STEAM_ID_A, units, revision)])
}

macro_rules! storage_page {
    () => {{
        VIEW_MODE.set(ItemViewMode::List);
        mount_at("/storage", || {
            view! {
                <style>{CSS}</style>
                <StoragePage />
            }
        })
        .await
    }};
}

#[wasm_bindgen_test]
async fn a_unit_whose_items_have_not_arrived_is_pending_not_empty() {
    let api = FakeApi::install();
    api.respond(ITEMS, |_| Reply::json(answer(&[])));
    let host = storage_page!();
    let mut loading = snapshot(vec![unit("u1", "Unit A", false)], 101);
    loading.accounts[0].snapshot.loading_units = true;
    api.push(&loading).await;
    until(|| !api.calls().is_empty()).await;
    settle().await;
    let newer = Gate::new();
    let held = newer.clone();
    api.respond(ITEMS, move |_| Reply::json(answer(&[])).after(&held));
    api.push(&snapshot(vec![unit("u1", "Unit A", true)], 102))
        .await;
    assert!(!shows_text(&host, copy::UNIT_EMPTY));
    // The answer to the newer revision settles it.
    until(|| api.calls_to(ITEMS).len() == 2).await;
    assert!(!shows_text(&host, copy::UNIT_EMPTY));
    newer.open().await;
    until(|| shows_text(&host, copy::UNIT_EMPTY)).await;
}

#[wasm_bindgen_test]
async fn a_unit_still_empty_after_the_refetch_is_shown_as_empty() {
    let api = FakeApi::install();
    api.respond(ITEMS, |_| Reply::json(answer(&[])));
    let host = storage_page!();
    api.push(&snapshot(vec![unit("u1", "Unit A", true)], 151))
        .await;
    api.push(&snapshot(vec![unit("u1", "Unit A", true)], 152))
        .await;
    until(|| shows_text(&host, copy::UNIT_EMPTY)).await;
}

#[wasm_bindgen_test]
async fn a_failed_refetch_ends_the_loading_state() {
    let api = FakeApi::install();
    let fails = Rc::new(Cell::new(false));
    let failing = Rc::clone(&fails);
    api.respond(ITEMS, move |_| {
        if failing.get() {
            Reply::status(400, json!({ "error": "no" }))
        } else {
            Reply::json(answer(&[]))
        }
    });
    let host = storage_page!();
    api.push(&snapshot(vec![unit("u1", "Unit A", true)], 171))
        .await;
    until(|| shows_text(&host, copy::UNIT_EMPTY)).await;
    fails.set(true);
    api.push(&snapshot(vec![unit("u1", "Unit A", true)], 172))
        .await;
    assert!(!shows_text(&host, copy::UNIT_EMPTY));
    until(|| shows_text(&host, copy::UNIT_EMPTY)).await;
}

#[wasm_bindgen_test]
async fn switching_unit_starts_its_contents_at_the_top() {
    let api = FakeApi::install();
    let items: Vec<_> = (0..200)
        .map(|index| {
            let unit = if index % 2 == 0 { "u1" } else { "u2" };
            named_item(&index.to_string(), &format!("Item {index}"), unit, unit)
        })
        .collect();
    api.respond(ITEMS, move |_| Reply::json(answer(&items)));
    let host = storage_page!();
    let units = vec![unit("u1", "Unit A", true), unit("u2", "Unit B", true)];
    api.push(&snapshot(units, 201)).await;
    until(|| exists(&host, "[role=rowgroup]")).await;
    let scroller = || find(&host, "[role=rowgroup]");
    scroller().set_scroll_top(500);
    settle().await;
    assert_eq!(scroller().scroll_top(), 500);
    click(&button(&host, "Unit B")).await;
    assert_eq!(scroller().scroll_top(), 0);
    assert!(shows_text(&host, "Item 1"));
}

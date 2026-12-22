//! Ports the tests of the stale and sync error banners, and of the inventory prefetch.

use super::samples::{alpha, bravo, connecting, sync_failed, with_auth};
use crate::support::fixtures::{STEAM_ID_A, app_snapshot};
use crate::support::{
    FakeApi, Gate, Reply, all, button, click, exists, find, focused, mount, settle, shows_text,
    sleep, text_of, until,
};
use leptos::prelude::*;
use oi_core::items::listed_inventory::ListedInventory;
use oi_core::settings::types::Settings;
use oi_web::client::{use_app_snapshot, use_remote_data, use_scoped_path};
use oi_web::components::inventory_prefetch::InventoryPrefetch;
use oi_web::components::page_header::PageHeader;
use oi_web::components::stale_banner::StaleBanner;
use oi_web::components::sync_error::SyncError;
use oi_web::stores::{SETTINGS, select_account};
use serde_json::json;
use std::cell::Cell;
use std::rc::Rc;
use std::time::Duration;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlButtonElement;

const RECONNECTING: &str = "Lost the live connection to the server. Reconnecting…";
const REFRESH_FAILED: &str = "Couldn't refresh this page.";

/// A page that reads the live stream.
#[component]
fn Page() -> impl IntoView {
    let snapshot = use_app_snapshot();
    view! {
        <StaleBanner />
        <PageHeader title="Page" />
        <p>{move || snapshot.read().accounts.len()}</p>
    }
}

#[wasm_bindgen_test]
async fn a_lost_stream_is_announced_until_it_is_back() {
    let api = FakeApi::install();
    let host = mount(Page).await;
    api.push(&app_snapshot([alpha()])).await;
    let announced = find(&host, "[role=status]");
    assert_eq!(text_of(&announced), "");
    assert!(!exists(&host, "button"));

    api.drop_streams(false).await;
    assert_eq!(text_of(&announced), RECONNECTING);
    assert!(shows_text(&host, "Showing data from "));
    assert!(shows_text(&host, "(just now)."));

    // A retry that works takes the button away, and the heading gets its focus.
    click(&button(&host, "Retry now")).await;
    assert_eq!(api.streams_opened(), 2);
    api.push(&app_snapshot([alpha()])).await;
    assert_eq!(text_of(&announced), "");
    assert!(!exists(&host, "button"));
    until(|| focused().is_some_and(|focused| focused.tag_name() == "H1")).await;
}

#[wasm_bindgen_test]
async fn a_failed_refresh_is_retried_from_the_banner() {
    let api = FakeApi::install();
    let works = Rc::new(Cell::new(true));
    let working = Rc::clone(&works);
    api.respond("/api/banner", move |_| {
        if working.get() {
            Reply::json(json!("data"))
        } else {
            Reply::status(400, json!({ "error": "busy" }))
        }
    });
    let revision = RwSignal::new(1);
    let host = mount(move || {
        let path = Signal::stored(Some("/api/banner".to_owned()));
        let data = use_remote_data::<String>(path, revision).ready();
        view! {
            <StaleBanner />
            <p id="data">{move || data.get().map(|data| data.to_string())}</p>
        }
    })
    .await;
    until(|| text_of(&find(&host, "#data")) == "data").await;
    works.set(false);
    revision.set(2);
    until(|| exists(&host, "button")).await;
    assert_eq!(text_of(&find(&host, "[role=status]")), REFRESH_FAILED);

    works.set(true);
    let before = api.calls().len();
    click(&button(&host, "Retry now")).await;
    until(|| !exists(&host, "button")).await;
    assert_eq!(api.calls().len(), before + 1);
    assert_eq!(text_of(&find(&host, "[role=status]")), "");
}

#[wasm_bindgen_test]
async fn a_failed_sync_can_be_tried_again() {
    let api = FakeApi::install();
    let gate = Gate::new();
    let held = gate.clone();
    api.respond("/api/refresh", move |_| Reply::offline().after(&held));
    let host = mount(|| view! { <SyncError /> }).await;
    api.push(&app_snapshot([alpha()])).await;
    assert!(!exists(&host, "[role=alert]"));

    api.push(&app_snapshot([sync_failed(alpha(), false)])).await;
    // On its own, the account needs no naming.
    assert_eq!(text_of(&find(&host, "[role=alert] p")), "boom");
    click(&button(&host, "Try again")).await;
    let call = api.calls().remove(0);
    assert!(
        call.path.starts_with("/api/refresh?currency="),
        "{}",
        call.path
    );
    assert_eq!(call.body, Some(json!({ "accountId": STEAM_ID_A })));
    button(&host, "Retrying…");
    gate.open().await;
    button(&host, "Try again");
}

#[wasm_bindgen_test]
async fn among_several_accounts_a_failed_sync_names_its_own() {
    let api = FakeApi::install();
    let host = mount(|| view! { <SyncError /> }).await;
    api.push(&app_snapshot([sync_failed(alpha(), true), bravo()]))
        .await;
    assert_eq!(all(&host, "[role=alert]").len(), 1);
    assert!(shows_text(&host, "Alpha: boom"));
    use wasm_bindgen::JsCast;
    let retry: HtmlButtonElement = button(&host, "Retrying…").unchecked_into();
    assert!(retry.disabled());
}

#[wasm_bindgen_test]
async fn the_inventory_is_fetched_once_an_account_is_connected() {
    let api = FakeApi::install();
    select_account(STEAM_ID_A);
    let host = mount(|| view! { <InventoryPrefetch /> }).await;
    api.push(&app_snapshot([with_auth(alpha(), connecting("x"))]))
        .await;
    sleep(Duration::from_millis(50)).await;
    assert!(api.calls_to("/api/items").is_empty());

    api.push(&app_snapshot([alpha()])).await;
    until(|| !api.calls_to("/api/items").is_empty()).await;
    let path = &api.calls_to("/api/items")[0].path;
    assert!(path.contains(&format!("account={STEAM_ID_A}")), "{path}");
    settle().await;
    assert_eq!(text_of(&host), "");
}

#[wasm_bindgen_test]
async fn a_page_finds_the_prefetched_inventory_in_the_cache() {
    let api = FakeApi::install();
    select_account(STEAM_ID_A);
    api.respond("/api/items", |_| {
        Reply::json(json!({ "items": [], "currency": "USD", "priceUpdatedAt": null }))
    });
    let host = mount(|| {
        view! {
            <InventoryPrefetch />
            <Items />
        }
    })
    .await;
    api.push(&app_snapshot([alpha()])).await;
    until(|| !api.calls_to("/api/items").is_empty()).await;
    sleep(Duration::from_millis(50)).await;
    click(&button(&host, "Items")).await;
    // Shown at once, before its own request is answered.
    assert_eq!(text_of(&find(&host, "#items")), "0 USD");
}

/// Reads the inventory as the Items page does, once opened.
#[component]
fn Items() -> impl IntoView {
    let open = RwSignal::new(false);
    let page = move || {
        let path = use_scoped_path(Signal::derive(|| {
            format!("/api/items?{}", SETTINGS.with(Settings::price_query))
        }));
        let items = use_remote_data::<ListedInventory>(path, 1).ready();
        let text = move || {
            let items = items.get();
            items.map(|items| format!("{} {}", items.items.len(), items.currency))
        };
        view! { <p id="items">{text}</p> }
    };
    view! {
        <button on:click=move |_| open.set(true)>"Items"</button>
        {move || open.get().then(page)}
    }
}

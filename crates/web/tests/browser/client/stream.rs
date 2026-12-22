//! The live snapshot: one stream for the page, opened again when it is lost.

use crate::support::fixtures::{STEAM_ID_A, STEAM_ID_B, account_state, app_snapshot};
use crate::support::{FakeApi, find, mount, settle, sleep, text_of};
use leptos::prelude::*;
use oi_core::storage::types::AppSnapshot;
use oi_web::client::{
    retry_snapshot_connection, use_app_snapshot, use_snapshot_connection, use_snapshot_received,
    use_stale_data,
};
use serde_json::json;
use std::time::Duration;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

/// Longer than the first wait before a closed stream is opened again.
const REOPENED: Duration = Duration::from_millis(1_200);

#[component]
fn Status() -> impl IntoView {
    let snapshot = use_app_snapshot();
    let received = use_snapshot_received();
    let connection = use_snapshot_connection();
    let stale = use_stale_data();
    let text = move || {
        let since = match stale.read().last_snapshot_at {
            Some(_) => "known",
            None => "never",
        };
        let (accounts, received) = (snapshot.read().accounts.len(), received.get());
        let reconnecting = stale.read().reconnecting;
        format!(
            "{} {accounts} {received} {reconnecting} {since}",
            connection.get()
        )
    };
    view! { <p>{text}</p> }
}

fn status(host: &HtmlElement) -> String {
    text_of(&find(host, "p"))
}

fn two_accounts() -> AppSnapshot {
    app_snapshot([account_state(STEAM_ID_A), account_state(STEAM_ID_B)])
}

#[wasm_bindgen_test]
async fn readers_share_one_stream_that_closes_with_the_last_of_them() {
    let api = FakeApi::install();
    let mut first = mount(Status).await;
    // One reader on its own, where `Status` is several.
    let mut second = mount(|| {
        let snapshot = use_app_snapshot();
        move || snapshot.read().accounts.len()
    })
    .await;
    assert_eq!(status(&first), "connecting 0 false false never");
    assert_eq!(api.streams_opened(), 1);
    assert_eq!(api.open_streams()[0].url(), "/api/events");
    api.push(&two_accounts()).await;
    assert_eq!(status(&first), "open 2 true false known");
    assert_eq!(text_of(&second), "2");
    first.unmount();
    assert_eq!(api.open_streams().len(), 1);
    second.unmount();
    assert_eq!(api.open_streams().len(), 0);
    // What arrived is still there for whoever reads next, on a new stream.
    let host = mount(Status).await;
    assert_eq!(status(&host), "open 2 true false known");
    assert_eq!(api.streams_opened(), 2);
}

#[wasm_bindgen_test]
async fn a_stream_that_fails_before_any_data_is_disconnected_until_the_user_retries() {
    let api = FakeApi::install();
    let host = mount(Status).await;
    api.drop_streams(true).await;
    assert_eq!(status(&host), "disconnected 0 false false never");
    sleep(REOPENED).await;
    assert_eq!(api.streams_opened(), 1);
    retry_snapshot_connection();
    settle().await;
    assert_eq!(status(&host), "connecting 0 false false never");
    assert_eq!(api.streams_opened(), 2);
    api.push(&two_accounts()).await;
    assert_eq!(status(&host), "open 2 true false known");
}

#[wasm_bindgen_test]
async fn a_closed_stream_keeps_the_last_snapshot_and_is_opened_again() {
    let api = FakeApi::install();
    let host = mount(Status).await;
    api.push(&two_accounts()).await;
    api.drop_streams(true).await;
    assert_eq!(status(&host), "reconnecting 2 true true known");
    assert_eq!(api.open_streams().len(), 0);
    sleep(REOPENED).await;
    assert_eq!(api.open_streams().len(), 1);
    // A snapshot puts the waits back to the first one.
    api.push(&two_accounts()).await;
    api.drop_streams(true).await;
    sleep(REOPENED).await;
    assert_eq!(api.open_streams().len(), 1);
    // Down still: the second wait is longer than the first.
    api.drop_streams(true).await;
    sleep(REOPENED).await;
    assert_eq!(api.open_streams().len(), 0);
    retry_snapshot_connection();
    settle().await;
    assert_eq!(status(&host), "reconnecting 2 true true known");
    api.push(&app_snapshot([account_state(STEAM_ID_A)])).await;
    assert_eq!(status(&host), "open 1 true false known");
}

#[wasm_bindgen_test]
async fn a_stream_the_browser_reconnects_is_left_to_the_browser() {
    let api = FakeApi::install();
    let host = mount(Status).await;
    api.push(&two_accounts()).await;
    api.drop_streams(false).await;
    assert_eq!(status(&host), "reconnecting 2 true true known");
    sleep(REOPENED).await;
    assert_eq!(api.streams_opened(), 1);
    api.push(&two_accounts()).await;
    assert_eq!(status(&host), "open 2 true false known");
}

#[wasm_bindgen_test]
async fn a_lost_stream_nobody_reads_is_not_opened_again() {
    let api = FakeApi::install();
    let mut host = mount(Status).await;
    api.push(&two_accounts()).await;
    api.drop_streams(true).await;
    host.unmount();
    sleep(REOPENED).await;
    assert_eq!(api.streams_opened(), 1);
}

#[wasm_bindgen_test]
async fn a_shape_this_page_cannot_read_is_said_only_before_the_first_snapshot() {
    let api = FakeApi::install();
    let host = mount(Status).await;
    api.push_text(r#"{"auth":{"status":"ready"}}"#).await;
    assert_eq!(status(&host), "incompatible 0 false false never");
    api.push(&two_accounts()).await;
    api.push_text("not json").await;
    assert_eq!(status(&host), "open 2 true false known");
}

#[wasm_bindgen_test]
async fn a_server_from_before_last_login_is_understood() {
    let api = FakeApi::install();
    let host = mount(Status).await;
    let mut snapshot = json!(two_accounts());
    snapshot.as_object_mut().unwrap().remove("lastLogin");
    api.push_text(&snapshot.to_string()).await;
    assert_eq!(status(&host), "open 2 true false known");
}

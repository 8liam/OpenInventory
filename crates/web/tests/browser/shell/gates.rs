//! Ports `auth-gate.test.tsx` and `account-gate.test.tsx`.

use super::samples::{alpha, bravo, login_failed, selected, with_auth};
use crate::support::fixtures::{STEAM_ID_A, STEAM_ID_B, app_snapshot};
use crate::support::{
    FakeApi, Reply, button, click, exists, find, focused, holding, mount, mount_at, named, settle,
    shows_text, text_of, until,
};
use leptos::prelude::*;
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::storage::types::{AccountState, AppSnapshot, AuthState};
use oi_web::components::account_gate::AccountGate;
use oi_web::components::auth_gate::AuthGate;
use oi_web::components::page_header::PageHeader;
use oi_web::stores::select_account;
use serde_json::json;
use std::ops::Deref;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

async fn auth_gate() -> impl Deref<Target = HtmlElement> {
    mount(|| {
        view! {
            <AuthGate>
                <p id="inside">"app"</p>
            </AuthGate>
        }
    })
    .await
}

#[wasm_bindgen_test]
async fn the_auth_gate_loads_then_shows_the_app() {
    let api = FakeApi::install();
    let host = auth_gate().await;
    assert!(exists(&host, "[role=status][aria-busy=true]"));
    assert!(!exists(&host, "#inside"));

    api.push(&app_snapshot([alpha()])).await;
    assert_eq!(host.inner_text(), "app");
}

#[wasm_bindgen_test]
async fn the_auth_gate_reports_a_failed_first_connection() {
    let api = FakeApi::install();
    let host = auth_gate().await;
    api.drop_streams(false).await;
    assert_eq!(
        text_of(&find(&host, "h1")),
        "Can't reach the OpenInventory server"
    );
    click(&button(&host, "Try again")).await;
    assert_eq!(api.streams_opened(), 2);
    assert!(exists(&host, "[aria-busy=true]"));

    api.push_text("{\"other\": 1}").await;
    assert!(exists(&host, "button"));
    assert!(!shows_text(&host, "Try again"));
}

#[wasm_bindgen_test]
async fn the_auth_gate_asks_for_a_first_account_and_keeps_the_app_after_that() {
    let api = FakeApi::install();
    let host = auth_gate().await;
    api.push(&app_snapshot([])).await;
    assert_eq!(text_of(&find(&host, "h1")), "Connect your Steam account");
    assert!(!exists(&host, "#inside"));

    api.push(&app_snapshot([alpha()])).await;
    let app = find(&host, "#inside");
    api.push(&app_snapshot([alpha(), bravo()])).await;
    assert!(app.is_connected());
}

fn broken(account: AccountState) -> AccountState {
    with_auth(account, login_failed())
}

fn idle(account: AccountState) -> AccountState {
    with_auth(account, AuthState::Idle)
}

async fn gate(path: impl Into<Signal<String>>) -> impl Deref<Target = HtmlElement> {
    let path = path.into();
    mount_at("/", move || {
        view! {
            <AccountGate pathname=path>
                <PageHeader title="Page" />
                <p id="page">"page"</p>
            </AccountGate>
        }
    })
    .await
}

fn page(host: &HtmlElement) -> bool {
    exists(host, "#page")
}

#[wasm_bindgen_test]
async fn a_connected_account_sees_the_page_with_no_notice() {
    let api = FakeApi::install();
    let host = gate("/storage").await;
    api.push(&app_snapshot([alpha()])).await;
    assert!(page(&host));
    assert_eq!(text_of(&find(&host, "[role=status]")), "");
}

#[wasm_bindgen_test]
async fn a_one_account_page_asks_which_and_goes_on_with_the_choice() {
    let api = FakeApi::install();
    select_account(ALL_ACCOUNTS);
    let host = gate("/storage").await;
    api.push(&app_snapshot([alpha(), bravo()])).await;
    named(&host, "h2", "Choose an account");
    assert!(shows_text(
        &host,
        "Storage units belong to one account, so moves and renames always go to the account you pick."
    ));
    assert!(!page(&host));

    let choice = holding(&host, "section button", "Bravo");
    click(&choice).await;
    assert_eq!(selected().as_deref(), Some(STEAM_ID_B));
    assert!(page(&host));
    until(|| focused().is_some_and(|focused| focused.tag_name() == "H1")).await;
}

#[wasm_bindgen_test]
async fn pages_for_every_account_and_ungated_ones_skip_the_prompt() {
    let api = FakeApi::install();
    select_account(ALL_ACCOUNTS);
    let host = gate("/items").await;
    api.push(&app_snapshot([alpha(), bravo()])).await;
    assert!(page(&host));
    drop(host);

    select_account(STEAM_ID_B);
    let host = gate("/settings").await;
    api.push(&app_snapshot([alpha(), broken(bravo())])).await;
    assert!(page(&host));
}

#[wasm_bindgen_test]
async fn a_broken_account_shows_its_status_until_it_is_back() {
    let api = FakeApi::install();
    select_account(STEAM_ID_B);
    let host = gate("/storage").await;
    api.push(&app_snapshot([alpha(), broken(bravo())])).await;
    assert!(!page(&host));
    assert_eq!(text_of(&find(&host, "[role=alert]")), "Login failed");

    // The focused button goes with the status; the page's heading takes its place.
    button(&host, "Reconnect").focus().unwrap();
    api.push(&app_snapshot([alpha(), bravo()])).await;
    assert!(page(&host));
    settle().await;
    assert_eq!(focused().unwrap().tag_name(), "H1");
}

#[wasm_bindgen_test]
async fn beside_a_connected_account_a_broken_one_only_gets_a_notice() {
    let api = FakeApi::install();
    select_account(ALL_ACCOUNTS);
    let host = gate("/items").await;
    api.push(&app_snapshot([alpha(), broken(bravo())])).await;
    let paragraph = find(&host, "#page");
    assert_eq!(
        text_of(&find(&host, "[role=status]")),
        "Bravo isn't connected, so its items are left out of this view."
    );
    named(&host, "a", "Open settings");
    button(&host, "Reconnect");

    // Losing the notice leaves the page as it was.
    api.push(&app_snapshot([alpha(), bravo()])).await;
    assert!(!exists(&host, "a"));
    assert!(paragraph.is_connected());
}

#[wasm_bindgen_test]
async fn the_page_starts_anew_with_another_account_but_not_with_another_path() {
    let api = FakeApi::install();
    select_account(STEAM_ID_A);
    let path = RwSignal::new("/items".to_owned());
    let host = gate(path).await;
    api.push(&app_snapshot([alpha(), bravo()])).await;
    let first = find(&host, "#page");
    path.set("/storage".to_owned());
    settle().await;
    assert!(first.is_connected());
    select_account(STEAM_ID_B);
    settle().await;
    assert!(!first.is_connected());

    path.set("/settings".to_owned());
    settle().await;
    let settings = find(&host, "#page");
    select_account(STEAM_ID_A);
    settle().await;
    assert!(settings.is_connected());
}

#[wasm_bindgen_test]
async fn an_idle_account_is_asked_to_connect_once() {
    let api = FakeApi::install();
    let host = gate("/storage").await;
    api.push(&app_snapshot([idle(alpha())])).await;
    let calls = api.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].path, "/api/accounts/connect");
    assert_eq!(calls[0].method, "POST");
    assert_eq!(calls[0].body, Some(json!({ "accountId": STEAM_ID_A })));
    api.push(&AppSnapshot {
        revision: 2,
        ..app_snapshot([idle(alpha())])
    })
    .await;
    assert_eq!(api.calls().len(), 1);
    drop(host);
}

#[wasm_bindgen_test]
async fn a_failed_connect_is_tried_again_with_the_next_snapshot() {
    let api = FakeApi::install();
    api.respond("/api/accounts/connect", |_| Reply::offline());
    let host = gate("/storage").await;
    api.push(&app_snapshot([idle(alpha())])).await;
    settle().await;
    assert_eq!(api.calls().len(), 1);
    api.push(&AppSnapshot {
        revision: 2,
        ..app_snapshot([idle(alpha())])
    })
    .await;
    assert_eq!(api.calls().len(), 2);
    drop(host);
}

//! Ports the tests of the components that list, label, fix and remove accounts.

use super::samples::{alpha, bravo, dialog, login_failed, selected, with_auth};
use crate::support::fixtures::{STEAM_ID_A, STEAM_ID_B, app_snapshot};
use crate::support::{
    FakeApi, Gate, Reply, all, button, click, exists, find, focused, holding, mount, named, settle,
    shows_text, text_of, until,
};
use leptos::prelude::*;
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::accounts::types::{Account, AccountLabel};
use oi_core::storage::types::{AccountState, AuthState};
use oi_web::components::account_actions::AccountActions;
use oi_web::components::account_row::AccountRow;
use oi_web::components::account_status::AccountStatus;
use oi_web::components::account_switcher::AccountSwitcher;
use oi_web::components::accounts_panel::AccountsPanel;
use oi_web::stores::select_account;
use serde_json::json;
use std::ops::Deref;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

#[wasm_bindgen_test]
async fn reconnect_posts_the_account_once_while_it_is_busy() {
    let api = FakeApi::install();
    let gate = Gate::new();
    let held = gate.clone();
    api.respond("/api/accounts/reconnect", move |_| {
        Reply::json(json!({})).after(&held)
    });
    let host = mount(|| view! { <AccountActions steam_id=STEAM_ID_A /> }).await;
    click(&button(&host, "Reconnect")).await;
    click(&button(&host, "Reconnecting…")).await;
    let calls = api.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].path, "/api/accounts/reconnect");
    assert_eq!(calls[0].method, "POST");
    assert_eq!(calls[0].body, Some(json!({ "accountId": STEAM_ID_A })));
    gate.open().await;
    button(&host, "Reconnect");
}

#[wasm_bindgen_test]
async fn a_failed_reconnect_says_why() {
    let api = FakeApi::install();
    api.respond("/api/accounts/reconnect", |_| {
        Reply::status(500, json!({ "error": "boom" }))
    });
    let host = mount(|| view! { <AccountActions steam_id=STEAM_ID_A /> }).await;
    click(&button(&host, "Reconnect")).await;
    until(|| exists(&host, "[role=alert]")).await;
    assert_eq!(text_of(&find(&host, "[role=alert]")), "boom");
}

#[wasm_bindgen_test]
async fn sign_in_again_opens_the_dialog_for_the_account() {
    let _api = FakeApi::install();
    let host = mount(|| view! { <AccountActions steam_id=STEAM_ID_A /> }).await;
    click(&button(&host, "Sign in again")).await;
    let asked = dialog();
    assert!(asked.open);
    assert_eq!(asked.target.as_deref(), Some(STEAM_ID_A));
}

#[wasm_bindgen_test]
async fn an_account_status_names_the_account_and_follows_it() {
    let _api = FakeApi::install();
    let account = RwSignal::new(with_auth(alpha(), AuthState::Idle));
    let host = mount(move || view! { <AccountStatus account=account /> }).await;
    named(&host, "section", "Alpha isn't connected");
    assert_eq!(
        text_of(&find(&host, "[role=status]")),
        "Connecting to Steam…"
    );
    account.set(with_auth(alpha(), login_failed()));
    settle().await;
    assert_eq!(text_of(&find(&host, "[role=alert]")), "Login failed");
    button(&host, "Sign in again");
}

type Removed = RwSignal<Vec<String>>;

async fn row(account: AccountState) -> (impl Deref<Target = HtmlElement>, Removed) {
    let removed = RwSignal::new(Vec::new());
    let on_removed = Callback::new(move |id| removed.update(|ids: &mut Vec<String>| ids.push(id)));
    let host = mount(move || view! { <AccountRow account=account on_removed=on_removed /> }).await;
    (host, removed)
}

async fn pick_label(host: &HtmlElement, label: &str) {
    click(&named(host, "[role=combobox]", "Label for Alpha")).await;
    click(&holding(host, "[role=option]", label)).await;
}

#[wasm_bindgen_test]
async fn a_label_is_saved_and_cleared() {
    let api = FakeApi::install();
    let (host, _) = row(alpha()).await;
    assert!(shows_text(&host, "Alpha"));
    assert!(shows_text(&host, "Connected"));
    assert!(!shows_text(&host, "Reconnect"));
    pick_label(&host, "Trade").await;
    let saved = api.calls_to("/api/accounts/label").remove(0);
    assert_eq!(saved.method, "POST");
    assert_eq!(
        saved.body,
        Some(json!({ "accountId": STEAM_ID_A, "label": "trade" }))
    );
    drop(host);

    let labelled = AccountState {
        account: Account {
            label: Some(AccountLabel::Main),
            ..alpha().account
        },
        ..alpha()
    };
    let (host, _) = row(labelled).await;
    pick_label(&host, "No label").await;
    let cleared = api.calls_to("/api/accounts/label").remove(1);
    assert_eq!(
        cleared.body,
        Some(json!({ "accountId": STEAM_ID_A, "label": null }))
    );
}

#[wasm_bindgen_test]
async fn a_label_that_was_not_saved_says_why() {
    let api = FakeApi::install();
    api.respond("/api/accounts/label", |_| {
        Reply::status(400, json!({ "error": "bad label" }))
    });
    let (host, _) = row(alpha()).await;
    pick_label(&host, "Alt").await;
    until(|| exists(&host, "[role=alert]")).await;
    assert_eq!(text_of(&find(&host, "[role=alert]")), "bad label");
}

#[wasm_bindgen_test]
async fn a_failed_account_can_be_fixed_in_its_row() {
    let _api = FakeApi::install();
    let (host, _) = row(with_auth(alpha(), login_failed())).await;
    assert!(shows_text(&host, "Login failed"));
    button(&host, "Reconnect");
}

#[wasm_bindgen_test]
async fn removing_an_account_needs_a_confirmation() {
    let api = FakeApi::install();
    let (host, removed) = row(alpha()).await;
    click(&button(&host, "Remove Alpha")).await;
    named(&host, "dialog[open]", "Remove Alpha?");
    click(&button(&host, "Cancel")).await;
    assert!(api.calls().is_empty());

    click(&button(&host, "Remove Alpha")).await;
    click(&find(&host, "dialog input")).await;
    click(&button(&host, "Remove account")).await;
    until(|| !removed.get_untracked().is_empty()).await;
    assert_eq!(removed.get_untracked(), [STEAM_ID_A]);
    let calls = api.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].path, "/api/accounts/remove");
    assert_eq!(calls[0].body, Some(json!({ "accountId": STEAM_ID_A })));
}

#[wasm_bindgen_test]
async fn the_switcher_is_empty_until_there_is_an_account() {
    let api = FakeApi::install();
    let host = mount(|| view! { <AccountSwitcher /> }).await;
    api.push(&app_snapshot([])).await;
    assert_eq!(text_of(&host), "");

    api.push(&app_snapshot([alpha()])).await;
    assert!(shows_text(&host, "Alpha"));
    assert!(!exists(&host, "[role=combobox]"));
    click(&button(&host, "Add account")).await;
    assert!(dialog().open);
}

async fn open_switcher(host: &HtmlElement) {
    click(&named(host, "[role=combobox]", "Account")).await;
}

#[wasm_bindgen_test]
async fn the_switcher_picks_an_account_or_all_of_them() {
    let api = FakeApi::install();
    let host = mount(|| view! { <AccountSwitcher /> }).await;
    api.push(&app_snapshot([alpha(), bravo()])).await;
    open_switcher(&host).await;
    assert_eq!(all(&host, "[role=option]").len(), 4);
    click(&holding(&host, "[role=option]", "Bravo")).await;
    assert_eq!(selected().as_deref(), Some(STEAM_ID_B));
    open_switcher(&host).await;
    click(&holding(&host, "[role=option]", "All accounts")).await;
    assert_eq!(selected().as_deref(), Some(ALL_ACCOUNTS));
}

#[wasm_bindgen_test]
async fn adding_an_account_from_the_switcher_keeps_the_selection() {
    let api = FakeApi::install();
    select_account(STEAM_ID_A);
    let host = mount(|| view! { <AccountSwitcher /> }).await;
    api.push(&app_snapshot([alpha(), bravo()])).await;
    open_switcher(&host).await;
    click(&holding(&host, "[role=option]", "Add account")).await;
    assert!(dialog().open);
    assert_eq!(selected().as_deref(), Some(STEAM_ID_A));
}

#[wasm_bindgen_test]
async fn the_panel_lists_accounts_and_keeps_focus_when_one_is_removed() {
    let api = FakeApi::install();
    let host = mount(|| view! { <AccountsPanel /> }).await;
    api.push(&app_snapshot([alpha(), bravo()])).await;
    assert!(shows_text(&host, "Steam accounts"));
    assert_eq!(all(&host, "li.\\@container").len(), 2);
    let own_row = |name: &str| holding(&host, "li.\\@container", name);
    let bravo_row = own_row("Bravo");

    click(&button(&own_row("Alpha"), "Remove Alpha")).await;
    let confirmation = find(&own_row("Alpha"), "dialog");
    click(&find(&confirmation, "input")).await;
    click(&button(&confirmation, "Remove account")).await;
    until(|| !api.calls_to("/api/accounts/remove").is_empty()).await;
    settle().await;
    api.push(&app_snapshot([bravo()])).await;
    assert_eq!(all(&host, "li.\\@container").len(), 1);
    assert!(bravo_row.is_connected());
    let add = button(&host, "Add account");
    until(|| focused().as_ref() == Some(&add)).await;

    click(&add).await;
    assert!(dialog().open);
}

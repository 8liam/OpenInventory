//! Which account(s) the page looks at, and refreshing them.

use crate::support::fixtures::{
    STEAM_ID_A, STEAM_ID_B, account_state, app_snapshot, storage_snapshot,
};
use crate::support::{FakeApi, Gate, Reply, click, find, mount, settle, text_of, until};
use leptos::prelude::*;
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::storage::types::{AccountState, AuthState, StorageSnapshot, StorageUnit};
use oi_web::client::{
    use_refresh_accounts, use_scoped_accounts, use_scoped_path, use_single_account,
    use_single_account_id, use_single_account_label, use_storage_snapshot,
};
use oi_web::stores::{SELECTED_ACCOUNT, Store, select_account};
use serde_json::json;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

const STORAGE_KEY: &str = "openinventory:selected-account";

fn bravo() -> AccountState {
    AccountState {
        display_name: Some("Bravo".to_owned()),
        snapshot: StorageSnapshot {
            loading_units: true,
            sync_error: Some("CS2 is running".to_owned()),
            revision: 4,
            ..storage_snapshot()
        },
        ..account_state(STEAM_ID_B)
    }
}

fn alpha() -> AccountState {
    let unit = StorageUnit {
        id: "u1".to_owned(),
        name: "Unit A".to_owned(),
        item_count: 1,
        loaded: true,
    };
    AccountState {
        snapshot: StorageSnapshot {
            units: vec![unit],
            ..storage_snapshot()
        },
        ..account_state(STEAM_ID_A)
    }
}

#[component]
fn View() -> impl IntoView {
    let path = use_scoped_path(Signal::stored("/api/items?currency=USD".to_owned()));
    let id = use_single_account_id();
    let account = use_single_account();
    let label = use_single_account_label();
    let scoped = use_scoped_accounts();
    let storage = use_storage_snapshot();
    let name = move || account.get().and_then(|account| account.display_name);
    let summary = move || {
        let storage = storage.read();
        format!(
            "{:?} units={} loading={} error={:?} revision={}",
            storage.auth.status(),
            storage.units.len(),
            storage.loading_units,
            storage.sync_error,
            storage.revision
        )
    };
    view! {
        <p id="path">{move || format!("{:?}", path.get())}</p>
        <p id="single">{move || format!("{:?} {:?} {:?}", id.get(), name(), label.get())}</p>
        <p id="scoped">{move || scoped.read().len()}</p>
        <p id="storage">{summary}</p>
    }
}

fn line(host: &HtmlElement, id: &str) -> String {
    text_of(&find(host, id))
}

#[wasm_bindgen_test]
async fn the_view_follows_the_selection_and_the_live_accounts() {
    let api = FakeApi::install();
    let host = mount(View).await;
    assert_eq!(line(&host, "#path"), "None");
    assert_eq!(line(&host, "#single"), "None None None");
    assert_eq!(
        line(&host, "#storage"),
        "SignedOut units=0 loading=false error=None revision=0"
    );

    // One account is the account, without a label that would say nothing.
    api.push(&app_snapshot([alpha()])).await;
    assert_eq!(
        line(&host, "#path"),
        format!("Some(\"/api/items?currency=USD&account={STEAM_ID_A}\")")
    );
    assert_eq!(
        line(&host, "#single"),
        format!("Some(\"{STEAM_ID_A}\") Some(\"Alpha\") None")
    );

    api.push(&app_snapshot([alpha(), bravo()])).await;
    select_account(STEAM_ID_B);
    settle().await;
    assert_eq!(
        line(&host, "#single"),
        format!("Some(\"{STEAM_ID_B}\") Some(\"Bravo\") Some(\"Bravo\")")
    );

    select_account(ALL_ACCOUNTS);
    settle().await;
    assert_eq!(
        line(&host, "#path"),
        "Some(\"/api/items?currency=USD&account=all\")"
    );
    assert_eq!(line(&host, "#single"), "None None None");
    assert_eq!(line(&host, "#scoped"), "2");
    assert_eq!(
        line(&host, "#storage"),
        "Ready units=0 loading=true error=Some(\"CS2 is running\") revision=5"
    );

    // Everything is one account again once the other is removed.
    api.push(&app_snapshot([alpha()])).await;
    assert_eq!(line(&host, "#scoped"), "1");
    assert_eq!(
        line(&host, "#storage"),
        "Ready units=1 loading=false error=None revision=1"
    );
}

#[wasm_bindgen_test]
fn the_choice_is_remembered_as_plain_text() {
    let _api = FakeApi::install();
    let storage = window().local_storage().unwrap().unwrap();
    select_account(STEAM_ID_B);
    assert_eq!(
        storage.get_item(STORAGE_KEY).unwrap().as_deref(),
        Some(STEAM_ID_B)
    );
    assert!(SELECTED_ACCOUNT.with_untracked(|selected| selected.as_deref() == Some(STEAM_ID_B)));
    storage.set_item(STORAGE_KEY, "all").unwrap();
    let reloaded = Store::<oi_web::stores::SelectedAccount>::new();
    assert!(reloaded.with_untracked(|selected| selected.as_deref() == Some("all")));
    storage.remove_item(STORAGE_KEY).unwrap();
    let fresh = Store::<oi_web::stores::SelectedAccount>::new();
    assert!(fresh.with_untracked(|selected| selected.as_deref().is_none()));
}

#[component]
fn Refresh() -> impl IntoView {
    let refresh = use_refresh_accounts();
    let text = move || {
        format!(
            "{} busy={} can={} skipped={} error={:?}",
            refresh.scope_label.get(),
            refresh.busy.get(),
            refresh.can_refresh.get(),
            refresh.skipped.get(),
            refresh.error.get()
        )
    };
    view! { <button on:click=move |_| refresh.refresh.run(())>{text}</button> }
}

#[wasm_bindgen_test]
async fn refreshing_covers_connected_accounts_and_names_each_failure() {
    let api = FakeApi::install();
    let gate = Gate::new();
    let held = gate.clone();
    api.respond("/api/refresh", move |call| {
        let failed = call.body == Some(json!({ "accountId": STEAM_ID_B }));
        let reply = if failed {
            Reply::status(409, json!({ "error": "CS2 is running" }))
        } else {
            Reply::json(json!({}))
        };
        reply.after(&held)
    });
    let host = mount(Refresh).await;
    let button = find(&host, "button");
    assert_eq!(
        text_of(&button),
        "all accounts busy=false can=false skipped=0 error=None"
    );
    let mut idle = account_state("76561198000000003");
    idle.snapshot.auth = AuthState::Idle;
    api.push(&app_snapshot([alpha(), bravo(), idle])).await;
    assert_eq!(
        text_of(&button),
        "Alpha busy=false can=true skipped=0 error=None"
    );
    select_account(ALL_ACCOUNTS);
    settle().await;
    click(&button).await;
    assert_eq!(
        text_of(&button),
        "all accounts busy=true can=true skipped=1 error=None"
    );
    // Both at once, not one after the other.
    let calls = api.calls_to("/api/refresh");
    assert_eq!(calls.len(), 2);
    assert_eq!(
        calls[0].path,
        "/api/refresh?currency=USD&marketplace=buff163"
    );
    gate.open().await;
    until(|| text_of(&button).contains("busy=false")).await;
    assert_eq!(
        text_of(&button),
        "all accounts busy=false can=true skipped=1 error=Some(\"Refresh failed. Bravo: CS2 is running\")"
    );
}

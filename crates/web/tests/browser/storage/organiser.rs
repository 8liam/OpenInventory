//! `organiser-panel.test.tsx`, ported. Every test has an account, and so rules, of its own.

use super::rule_form::add_rule;
use super::samples::{item_in, list, unit};
use crate::support::{FakeApi, Reply, button, click, exists, mount, named, shows_text, until};
use leptos::prelude::*;
use oi_core::storage::config::storage_api::TRANSFER_PLAN;
use oi_web::components::organiser_panel::OrganiserPanel;
use oi_web::components::organiser_panel::config::{
    BUSY, ITEMS_UNAVAILABLE, MOVE_UP, NEEDS_RULES, NO_RULES, REMOVE, RUN, dialog,
};
use serde_json::json;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

/// The panel of `account`, which has no rules yet.
macro_rules! panel {
    ($account:literal, $ready:expr, $busy:expr) => {{
        let storage = window().local_storage().unwrap().unwrap();
        let key = concat!("openinventory:organiser-rules:", $account);
        storage.remove_item(key).unwrap();
        mount(|| {
            view! {
                <OrganiserPanel
                    items=list([item_in("a", "inventory")])
                    items_ready=$ready
                    units=vec![unit("u1", "Unit A", 0)]
                    account_id=Some($account.to_owned())
                    busy=$busy
                />
            }
        })
        .await
    }};
}

fn is_blocked(host: &HtmlElement) -> bool {
    button(host, RUN).get_attribute("aria-disabled").unwrap() == "true"
}

#[wasm_bindgen_test]
async fn what_blocks_a_run_is_said() {
    let api = FakeApi::install();
    let host = panel!("test-empty", true, false);
    assert!(shows_text(&host, NO_RULES));
    assert!(shows_text(&host, NEEDS_RULES));
    assert!(is_blocked(&host));
    // It can still be pressed, and does nothing.
    click(&button(&host, RUN)).await;
    assert!(!exists(&host, "dialog[open]"));
    let host = panel!("test-loading", false, false);
    assert!(shows_text(&host, ITEMS_UNAVAILABLE));
    let host = panel!("test-busy", true, true);
    assert!(shows_text(&host, BUSY));
    assert!(is_blocked(&host));
    assert!(api.calls().is_empty());
}

#[wasm_bindgen_test]
async fn a_rule_is_listed_in_words_moved_and_removed() {
    let _api = FakeApi::install();
    let host = panel!("test-rules", true, false);
    add_rule(&host, "Rifle", "Unit A").await;
    assert!(shows_text(&host, "type is Rifle → Unit A"));
    assert!(!shows_text(&host, NO_RULES));
    assert!(!is_blocked(&host));
    add_rule(&host, "Knife", "Unit A").await;
    let order = || {
        let text = crate::support::text_of(&host);
        text.find("type is Knife") < text.find("type is Rifle")
    };
    assert!(!order());
    let up = crate::support::all(&host, &format!("[aria-label='{MOVE_UP}']"));
    click(&up[1]).await;
    assert!(order());
    click(&button(&host, REMOVE)).await;
    click(&button(&host, REMOVE)).await;
    assert!(shows_text(&host, NO_RULES));
}

#[wasm_bindgen_test]
async fn a_plan_is_reviewed_then_sent() {
    let api = FakeApi::install();
    api.respond(TRANSFER_PLAN, |_| Reply::json(json!({ "ok": true })));
    let host = panel!("test-run", true, false);
    add_rule(&host, "Rifle", "Unit A").await;
    click(&button(&host, RUN)).await;
    assert!(exists(&host, "dialog[open]"));
    click(&named(&host, "input", dialog::ACKNOWLEDGEMENT)).await;
    assert!(api.calls().is_empty());
    click(&button(&host, dialog::CONFIRM)).await;
    until(|| api.calls().len() == 1).await;
    let call = &api.calls()[0];
    assert_eq!(call.path, TRANSFER_PLAN);
    let sent = json!({
        "accountId": "test-run",
        "steps": [{ "from": "inventory", "to": "u1", "itemIds": ["a"] }],
    });
    assert_eq!(call.body, Some(sent));
}

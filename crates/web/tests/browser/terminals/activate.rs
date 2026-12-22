//! `terminal-activate.test.tsx`, ported. Activating a Terminal cannot be undone, so on top of
//! that: one confirmed click sends one request, whatever is clicked while it runs.

use crate::support::fixtures::{STEAM_ID_A, STEAM_ID_B, account_state, app_snapshot};
use crate::support::{
    FakeApi, Gate, Reply, button, click, exists, find, focused, mount, named, press, settle,
    text_of, until,
};
use leptos::prelude::*;
use oi_core::storage::types::AccountState;
use oi_web::components::terminal_activate::{ActivateTrigger, TerminalActivate};
use serde_json::json;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

const ACTIVATE: &str = "Activate…";
const CONFIRM: &str = "Activate permanently";
const WORKING: &str = "Activating…";
const PATH: &str = "/api/terminals/activate";

macro_rules! mount_activate {
    ($account:expr, $trigger:expr) => {
        mount(move || {
            view! {
                <TerminalActivate
                    item_id="t1"
                    account_id=$account
                    name="Terminal"
                    trigger=$trigger
                />
            }
        })
        .await
    };
}

fn title(host: &HtmlElement) -> String {
    text_of(&find(host, "dialog h2"))
}

async fn open_and_acknowledge(host: &HtmlElement) {
    click(&button(host, ACTIVATE)).await;
    click(&named(host, "input", "I understand this can't be undone")).await;
}

#[wasm_bindgen_test]
async fn both_triggers_start_with_the_dialog_closed() {
    let _api = FakeApi::install();
    for trigger in [ActivateTrigger::Link, ActivateTrigger::Button] {
        let host = mount_activate!(STEAM_ID_A, trigger);
        let trigger = button(&host, ACTIVATE);
        assert_eq!(trigger.get_attribute("type").as_deref(), Some("button"));
        assert!(!exists(&host, "dialog[open]"));
    }
}

#[wasm_bindgen_test]
async fn it_asks_for_confirmation_naming_the_item_and_sends_nothing_until_confirmed() {
    let api = FakeApi::install();
    let host = mount_activate!(STEAM_ID_A, ActivateTrigger::Link);
    click(&button(&host, ACTIVATE)).await;
    assert!(exists(&host, "dialog:modal"));
    assert_eq!(title(&host), "Activate Terminal?");
    // Without the tick the button does nothing.
    let confirm = button(&host, CONFIRM);
    assert!(confirm.has_attribute("disabled"));
    click(&confirm).await;
    assert!(api.calls().is_empty());
    // Nor does backing out of an acknowledged dialog send anything, and the tick is gone.
    click(&find(&host, "input")).await;
    click(&button(&host, "Cancel")).await;
    until(|| !exists(&host, "dialog[open]")).await;
    click(&button(&host, ACTIVATE)).await;
    assert!(button(&host, CONFIRM).has_attribute("disabled"));
    assert!(api.calls().is_empty());
}

#[wasm_bindgen_test]
async fn confirming_posts_the_activation_for_that_account_and_item() {
    let api = FakeApi::install();
    let host = mount_activate!(STEAM_ID_A, ActivateTrigger::Link);
    open_and_acknowledge(&host).await;
    click(&button(&host, CONFIRM)).await;
    until(|| !exists(&host, "dialog[open]")).await;
    let calls = api.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].path, PATH);
    assert_eq!(calls[0].method, "POST");
    assert_eq!(
        calls[0].body,
        Some(json!({ "accountId": STEAM_ID_A, "id": "t1" }))
    );
}

#[wasm_bindgen_test]
async fn a_confirmed_click_sends_one_request_however_often_it_is_repeated() {
    let api = FakeApi::install();
    let gate = Gate::new();
    let held = gate.clone();
    api.respond(PATH, move |_| Reply::json(json!({})).after(&held));
    let host = mount_activate!(STEAM_ID_A, ActivateTrigger::Button);
    open_and_acknowledge(&host).await;
    let confirm = button(&host, CONFIRM);
    confirm.focus().unwrap();
    // Twice before anything can be drawn, as an impatient double click.
    confirm.click();
    confirm.click();
    settle().await;
    assert_eq!(api.calls().len(), 1);
    assert_eq!(text_of(&confirm), WORKING);
    assert_eq!(
        confirm.get_attribute("aria-disabled").as_deref(),
        Some("true")
    );
    assert_eq!(text_of(&find(&host, "[role=status]")), WORKING);
    assert!(button(&host, "Cancel").has_attribute("disabled"));
    assert!(find(&host, "input").has_attribute("disabled"));
    // The button keeps focus, so Enter reaches it too.
    assert_eq!(focused(), Some(confirm.clone()));
    press("Enter").await;
    click(&confirm).await;
    // Nor does asking again from behind the open dialog.
    button(&host, ACTIVATE).click();
    settle().await;
    assert_eq!(api.calls().len(), 1);
    gate.open().await;
    until(|| !exists(&host, "dialog[open]")).await;
    assert_eq!(api.calls().len(), 1);
}

#[wasm_bindgen_test]
async fn a_failed_activation_says_why_and_is_not_sent_again_by_itself() {
    let api = FakeApi::install();
    api.respond(PATH, |_| {
        Reply::status(502, json!({ "error": "Steam said no" }))
    });
    let host = mount_activate!(STEAM_ID_A, ActivateTrigger::Link);
    open_and_acknowledge(&host).await;
    click(&button(&host, CONFIRM)).await;
    until(|| exists(&host, "[role=alert]")).await;
    assert_eq!(text_of(&find(&host, "[role=alert]")), "Steam said no");
    assert!(exists(&host, "dialog[open]"));
    assert_eq!(api.calls().len(), 1);
    // Trying again is the user's own click.
    click(&button(&host, CONFIRM)).await;
    until(|| api.calls().len() == 2).await;
}

#[wasm_bindgen_test]
async fn with_several_accounts_the_confirmation_names_the_account() {
    let api = FakeApi::install();
    let host = mount_activate!(STEAM_ID_B, ActivateTrigger::Link);
    let bravo = AccountState {
        display_name: Some("Bravo".to_owned()),
        ..account_state(STEAM_ID_B)
    };
    api.push(&app_snapshot([account_state(STEAM_ID_A), bravo]))
        .await;
    click(&button(&host, ACTIVATE)).await;
    assert_eq!(title(&host), "Activate Terminal on Bravo?");
}

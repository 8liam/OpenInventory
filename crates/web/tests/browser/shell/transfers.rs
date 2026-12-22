//! Ports `transfer-status.test.tsx`.

use super::samples::{alpha, bravo, with_transfer};
use crate::support::fixtures::{STEAM_ID_A, app_snapshot};
use crate::support::{
    FakeApi, Reply, all, button, click, exists, find, focused, mount, settle, shows_text, text_of,
    until,
};
use leptos::prelude::*;
use oi_core::storage::types::{PlanProgress, TransferFailure, TransferState};
use oi_web::components::transfer_status::{TransferStatus, focus_transfer_status};
use serde_json::json;
use std::ops::Deref;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlButtonElement, HtmlElement};

fn running(done: u32) -> TransferState {
    TransferState::Running {
        total: 10,
        done,
        from_name: "Inventory".to_owned(),
        to_name: "Unit A".to_owned(),
        plan: None,
    }
}

fn finished(cancelled: bool, failures: usize) -> TransferState {
    let failure = |index| TransferFailure {
        item_id: format!("{index}"),
        name: format!("Item {index}"),
        reason: "locked".to_owned(),
    };
    TransferState::Finished {
        total: 10,
        done: 8,
        from_name: "Inventory".to_owned(),
        to_name: "Unit A".to_owned(),
        cancelled,
        failures: (0..failures).map(failure).collect(),
        plan: None,
    }
}

async fn status() -> impl Deref<Target = HtmlElement> {
    mount(|| view! { <TransferStatus /> }).await
}

async fn show(api: &FakeApi, transfer: TransferState) {
    api.push(&app_snapshot([with_transfer(alpha(), transfer)]))
        .await;
}

fn is_disabled(button: &HtmlElement) -> bool {
    use wasm_bindgen::JsCast;
    button.unchecked_ref::<HtmlButtonElement>().disabled()
}

#[wasm_bindgen_test]
async fn a_running_transfer_shows_how_far_it_is() {
    let api = FakeApi::install();
    let host = status().await;
    show(&api, TransferState::Idle).await;
    let region = find(&host, "[role=status][aria-label='Transfer status']");
    assert!(!exists(&host, "[role=progressbar]"));

    show(&api, running(4)).await;
    let bar = find(&host, "[role=progressbar]");
    assert_eq!(bar.get_attribute("aria-valuenow").unwrap(), "4");
    assert_eq!(bar.get_attribute("aria-valuemax").unwrap(), "10");
    assert!(shows_text(&host, "Moving 4 of 10 from Inventory to Unit A"));

    show(&api, running(5)).await;
    assert_eq!(bar.get_attribute("aria-valuenow").unwrap(), "5");
    assert!(shows_text(&host, "Moving 5 of 10 from Inventory to Unit A"));
    assert!(region.is_connected());
}

#[wasm_bindgen_test]
async fn a_transfer_can_be_cancelled_and_so_can_the_next() {
    let api = FakeApi::install();
    let host = status().await;
    show(&api, running(4)).await;
    let cancel = button(&host, "Cancel");
    click(&cancel).await;
    let call = api.calls().remove(0);
    assert_eq!(call.path, "/api/transfer/cancel");
    assert_eq!(call.body, Some(json!({ "accountId": STEAM_ID_A })));
    assert_eq!(text_of(&cancel), "Stopping after this item…");
    assert!(is_disabled(&cancel));

    show(&api, finished(true, 0)).await;
    assert!(shows_text(&host, "Moved 8 of 10 to Unit A · Cancelled."));
    // The same button, so the keyboard stays where it was.
    assert!(cancel.is_connected());
    assert_eq!(text_of(&cancel), "Dismiss");
    assert!(!is_disabled(&cancel));

    show(&api, running(1)).await;
    assert_eq!(text_of(&cancel), "Cancel");
    assert!(!is_disabled(&cancel));
}

#[wasm_bindgen_test]
async fn a_cancel_that_failed_can_be_tried_again() {
    let api = FakeApi::install();
    api.respond("/api/transfer/cancel", |_| {
        Reply::status(500, json!({ "error": "no" }))
    });
    let host = status().await;
    show(&api, running(4)).await;
    click(&button(&host, "Cancel")).await;
    until(|| shows_text(&host, "Could not cancel the move. Try again.")).await;
    assert!(!is_disabled(&button(&host, "Cancel")));
}

#[wasm_bindgen_test]
async fn a_finished_transfer_lists_what_failed_and_is_dismissed() {
    let api = FakeApi::install();
    let host = status().await;
    show(&api, finished(false, 1)).await;
    assert!(shows_text(&host, "Moved 8 of 10 to Unit A"));
    assert_eq!(text_of(&find(&host, "li")), "Item 0: locked");
    click(&button(&host, "Dismiss")).await;
    let call = api.calls().remove(0);
    assert_eq!(call.path, "/api/transfer/dismiss");
    assert_eq!(call.body, Some(json!({ "accountId": STEAM_ID_A })));

    show(&api, finished(false, 7)).await;
    assert_eq!(all(&host, "li").len(), 5);
    assert_eq!(text_of(&all(&host, "li")[4]), "…and 3 more");
}

#[wasm_bindgen_test]
async fn a_plan_names_its_steps() {
    let api = FakeApi::install();
    let host = status().await;
    let TransferState::Finished {
        total,
        done,
        from_name,
        to_name,
        ..
    } = finished(false, 0)
    else {
        unreachable!()
    };
    let plan = TransferState::Finished {
        total,
        done,
        from_name,
        to_name,
        cancelled: false,
        failures: Vec::new(),
        plan: Some(PlanProgress { step: 2, steps: 2 }),
    };
    show(&api, plan).await;
    assert!(shows_text(
        &host,
        "Organiser moved 8 of 10 items in 2 steps"
    ));
}

#[wasm_bindgen_test]
async fn every_account_has_a_banner_of_its_own() {
    let api = FakeApi::install();
    let host = status().await;
    api.push(&app_snapshot([
        with_transfer(alpha(), running(4)),
        with_transfer(bravo(), running(5)),
    ]))
    .await;
    assert_eq!(all(&host, "[role=progressbar]").len(), 2);
    assert!(shows_text(&host, "Bravo"));
}

#[wasm_bindgen_test]
async fn the_region_takes_focus_from_a_control_that_is_going_away() {
    let _api = FakeApi::install();
    let host = status().await;
    focus_transfer_status();
    settle().await;
    assert_eq!(focused(), Some(find(&host, "#transfer-status")));
}

//! `transfer-bar.test.tsx`, ported: picking a destination, confirming and sending the move.

use super::samples::{Items, item_in, list, unit};
use crate::support::fixtures::STEAM_ID_B;
use crate::support::{
    FakeApi, Gate, Reply, all, button, click, exists, find, mount, named, settle, shows_text,
    text_of, until,
};
use leptos::prelude::*;
use oi_core::copy::accounts;
use oi_core::items::types::ItemView;
use oi_core::storage::config::storage_api::TRANSFER;
use oi_core::storage::types::StorageUnit;
use oi_web::components::transfer_bar::TransferBar;
use oi_web::components::transfer_bar::config::{
    BACK, BUSY, CLEAR, CONFIRM_BUTTON, DESTINATION, INVENTORY, MIXED, MOVE, REGION_LABEL, confirm,
    selected_label,
};
use serde_json::json;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlButtonElement, HtmlElement};

pub fn units() -> Vec<StorageUnit> {
    vec![unit("u1", "Unit A", 10), unit("u2", "Unit B", 5)]
}

pub fn from_inventory() -> Items {
    list([item_in("i1", "inventory")])
}

/// The bar, and how often it cleared the selection.
macro_rules! bar {
    ($selected:expr, $units:expr) => {
        bar!($selected, $units, false)
    };
    ($selected:expr, $units:expr, $busy:expr) => {{
        let cleared = RwSignal::new(0);
        let (selected, units) = ($selected, $units);
        let host = mount(move || {
            let clear = move |()| cleared.update(|count: &mut i32| *count += 1);
            view! { <TransferBar selected=selected units=units busy=$busy on_clear=clear /> }
        })
        .await;
        (host, cleared)
    }};
}

pub fn picker(host: &HtmlElement) -> HtmlElement {
    named(host, "[role=combobox]", DESTINATION)
}

pub fn can_move(host: &HtmlElement) -> bool {
    let button: HtmlButtonElement = button(host, MOVE).unchecked_into();
    !button.disabled()
}

pub async fn option(host: &HtmlElement, name: &str) -> HtmlElement {
    click(&picker(host)).await;
    let options = all(host, "[role=option]");
    let mut options = options.into_iter();
    options.find(|option| shows_text(option, name)).unwrap()
}

/// Picks a destination and presses Move.
pub async fn ask_to_move(host: &HtmlElement, destination: &str) {
    click(&option(host, destination).await).await;
    click(&button(host, MOVE)).await;
}

#[wasm_bindgen_test]
async fn the_count_and_a_button_that_clears() {
    let _api = FakeApi::install();
    let (host, cleared) = bar!(from_inventory(), units());
    assert_eq!(
        find(&host, "[role=region]")
            .get_attribute("aria-label")
            .unwrap(),
        REGION_LABEL
    );
    assert!(shows_text(&host, &selected_label(1)));
    click(&button(&host, CLEAR)).await;
    assert_eq!(cleared.get_untracked(), 1);
}

#[wasm_bindgen_test]
async fn move_waits_for_a_destination_other_than_where_the_items_are() {
    let _api = FakeApi::install();
    let (host, _) = bar!(from_inventory(), units());
    assert!(!can_move(&host));
    let unit_a = option(&host, "Unit A").await;
    let options = all(&host, "[role=option]");
    assert!(
        !options
            .iter()
            .any(|option| text_of(option).starts_with(INVENTORY))
    );
    click(&unit_a).await;
    assert!(can_move(&host));
    let (host, _) = bar!(list([item_in("i2", "u1")]), units());
    option(&host, INVENTORY).await;
    let options = all(&host, "[role=option]");
    assert!(!options.iter().any(|option| shows_text(option, "Unit A")));
}

#[wasm_bindgen_test]
async fn a_unit_without_room_for_all_is_disabled() {
    let _api = FakeApi::install();
    let two = list([item_in("i1", "inventory"), item_in("i2", "inventory")]);
    let nearly = vec![unit("u1", "Unit A", 999), unit("u2", "Unit B", 998)];
    let (host, _) = bar!(two, nearly);
    let full = option(&host, "Unit A").await;
    assert_eq!(full.get_attribute("aria-disabled").unwrap(), "true");
    click(&full).await;
    assert!(!can_move(&host));
    let options = all(&host, "[role=option]");
    let room = options.iter().find(|option| shows_text(option, "Unit B"));
    click(room.unwrap()).await;
    assert!(can_move(&host));
}

#[wasm_bindgen_test]
async fn the_move_is_confirmed_then_sent_and_the_selection_cleared() {
    let api = FakeApi::install();
    let gate = Gate::new();
    let held = gate.clone();
    api.respond(TRANSFER, move |_| {
        Reply::json(json!({ "ok": true })).after(&held)
    });
    let (host, cleared) = bar!(from_inventory(), units());
    ask_to_move(&host, "Unit A").await;
    assert!(shows_text(&host, &confirm(1, INVENTORY, "Unit A")));
    assert!(api.calls().is_empty());
    click(&button(&host, CONFIRM_BUTTON)).await;
    // A second press while the first is on its way sends nothing.
    let buttons = all(&host, "button");
    let sending = buttons
        .iter()
        .find(|button| shows_text(button, CONFIRM_BUTTON));
    if let Some(sending) = sending {
        click(sending).await;
    }
    until(|| !api.calls().is_empty()).await;
    assert_eq!(cleared.get_untracked(), 0);
    gate.open().await;
    until(|| cleared.get_untracked() == 1).await;
    let calls = api.calls();
    assert_eq!(calls.len(), 1);
    assert_eq!(
        (calls[0].path.as_str(), calls[0].method.as_str()),
        (TRANSFER, "POST")
    );
    let sent = json!({
        "accountId": "76561198000000001",
        "from": "inventory",
        "to": "u1",
        "itemIds": ["i1"],
    });
    assert_eq!(calls[0].body, Some(sent));
}

#[wasm_bindgen_test]
async fn back_leaves_the_confirmation_without_sending() {
    let api = FakeApi::install();
    let (host, _) = bar!(from_inventory(), units());
    ask_to_move(&host, "Unit B").await;
    click(&button(&host, BACK)).await;
    assert!(can_move(&host));
    assert!(shows_text(&picker(&host), "Unit B"));
    assert!(api.calls().is_empty());
}

#[wasm_bindgen_test]
async fn a_failed_move_shows_the_error_and_keeps_the_selection() {
    let api = FakeApi::install();
    api.respond(TRANSFER, |_| {
        Reply::status(409, json!({ "error": "unit full" }))
    });
    let (host, cleared) = bar!(from_inventory(), units());
    ask_to_move(&host, "Unit A").await;
    click(&button(&host, CONFIRM_BUTTON)).await;
    until(|| exists(&host, "[role=alert]")).await;
    assert_eq!(text_of(&find(&host, "[role=alert]")), "unit full");
    settle().await;
    assert_eq!(cleared.get_untracked(), 0);
}

#[wasm_bindgen_test]
async fn a_mixed_selection_cannot_be_moved() {
    let _api = FakeApi::install();
    let first = || item_in("i1", "inventory");
    let (host, _) = bar!(list([first(), item_in("i2", "u1")]), units());
    assert!(shows_text(&host, MIXED));
    assert!(!can_move(&host));
    let foreign = ItemView {
        account_id: STEAM_ID_B.to_owned(),
        ..item_in("i2", "inventory")
    };
    let (host, _) = bar!(list([first(), foreign]), units());
    assert!(shows_text(&host, accounts::MIXED_ACCOUNTS));
    assert!(!can_move(&host));
}

#[wasm_bindgen_test]
async fn nothing_moves_while_another_transfer_runs() {
    let _api = FakeApi::install();
    let (host, _) = bar!(from_inventory(), units(), true);
    assert!(shows_text(&host, BUSY));
    assert!(!can_move(&host));
}

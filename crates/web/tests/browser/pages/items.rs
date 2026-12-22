//! The Items page: picking and moving, keys, notes and inspecting.

use super::samples::{CSS, account, answer, named_item, row, rows};
use crate::support::fixtures::{STEAM_ID_A, app_snapshot};
use crate::support::{
    FakeApi, Reply, all, button, click, exists, find, focused, mount_at, press, settle, shows_text,
    type_text, until,
};
use leptos::prelude::*;
use oi_core::items::types::ItemView;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::storage::config::storage_api::{ITEM_NOTE, ITEMS, TRANSFER};
use oi_core::storage::types::StorageUnit;
use oi_web::components::item_grid_card::CARD_INDEX_ATTRIBUTE;
use oi_web::components::item_note_editor;
use oi_web::components::transfer_bar::config as bar;
use oi_web::routes::ItemsPage;
use oi_web::stores::VIEW_MODE;
use serde_json::json;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlElement, HtmlInputElement, MouseEvent, MouseEventInit};

fn unit_a() -> StorageUnit {
    StorageUnit {
        id: "u1".to_owned(),
        name: "Unit A".to_owned(),
        item_count: 1,
        loaded: true,
    }
}

fn items() -> Vec<ItemView> {
    vec![
        named_item("1", "AK-47 | Redline", "inventory", "Inventory"),
        named_item("2", "M4A4 | Howl", "inventory", "Inventory"),
        named_item("3", "AWP | Asiimov", "u1", "Unit A"),
    ]
}

/// The page once its items are in.
macro_rules! items_page {
    ($api:ident) => {{
        $api.respond(ITEMS, |_| Reply::json(answer(&items())));
        VIEW_MODE.set(ItemViewMode::List);
        let host = mount_at("/items", || {
            view! {
                <style>{CSS}</style>
                <ItemsPage />
            }
        })
        .await;
        $api.push(&app_snapshot([account(STEAM_ID_A, vec![unit_a()], 1)]))
            .await;
        until(|| rows(&host).len() == 3).await;
        host
    }};
}

fn checkbox(row: &HtmlElement) -> HtmlInputElement {
    find(row, "input[type=checkbox]").unchecked_into()
}

fn picked(host: &HtmlElement) -> usize {
    let rows = rows(host);
    rows.iter().filter(|row| checkbox(row).checked()).count()
}

async fn shift_click(target: &HtmlElement) {
    let options = MouseEventInit::new();
    options.set_bubbles(true);
    options.set_cancelable(true);
    options.set_shift_key(true);
    let event = MouseEvent::new_with_mouse_event_init_dict("click", &options).unwrap();
    target.dispatch_event(&event).unwrap();
    settle().await;
}

#[wasm_bindgen_test]
async fn picked_items_are_moved_after_a_confirmation() {
    let api = FakeApi::install();
    api.respond(TRANSFER, |_| Reply::json(json!({ "ok": true })));
    let host = items_page!(api);
    assert!(!exists(
        &host,
        &format!("[role=region][aria-label='{}']", bar::REGION_LABEL)
    ));
    click(&checkbox(&row(&host, "Redline"))).await;
    click(&checkbox(&row(&host, "Howl"))).await;
    assert!(shows_text(&host, &bar::selected_label(2)));
    super::samples::pick(&host, bar::DESTINATION, "Unit A").await;
    click(&button(&host, bar::MOVE)).await;
    assert!(api.calls_to(TRANSFER).is_empty());
    click(&button(&host, bar::CONFIRM_BUTTON)).await;
    until(|| picked(&host) == 0).await;
    let calls = api.calls_to(TRANSFER);
    assert_eq!(calls.len(), 1);
    let body = calls[0].body.clone().unwrap();
    assert_eq!(
        (&body["from"], &body["to"]),
        (&json!("inventory"), &json!("u1"))
    );
    let mut ids: Vec<&str> = body["itemIds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap())
        .collect();
    ids.sort_unstable();
    assert_eq!(ids, ["1", "2"]);
}

/// React has no range selection either: shift changes nothing.
#[wasm_bindgen_test]
async fn a_shift_click_picks_one_row() {
    let api = FakeApi::install();
    let host = items_page!(api);
    let all_rows = rows(&host);
    click(&checkbox(&all_rows[0])).await;
    shift_click(&checkbox(&all_rows[2])).await;
    assert_eq!(picked(&host), 2);
    assert!(!checkbox(&rows(&host)[1]).checked());
    shift_click(&checkbox(&rows(&host)[2])).await;
    assert_eq!(picked(&host), 1);
}

#[wasm_bindgen_test]
async fn a_filter_that_hides_a_picked_row_drops_it_from_the_move() {
    let api = FakeApi::install();
    let host = items_page!(api);
    click(&find(&host, "[role=columnheader] input, [role=row] input")).await;
    assert_eq!(picked(&host), 3);
    let search = find(&host, "input[placeholder]");
    search.focus().unwrap();
    type_text("howl").await;
    until(|| rows(&host).len() == 1).await;
    assert!(shows_text(&host, &bar::selected_label(1)));
    type_text("nothing like it").await;
    until(|| rows(&host).is_empty()).await;
    assert!(!shows_text(&host, bar::MIXED));
}

#[wasm_bindgen_test]
async fn cards_are_reached_and_picked_with_the_keyboard() {
    let api = FakeApi::install();
    let host = items_page!(api);
    click(&button(&host, "Grid")).await;
    until(|| all(&host, "[role=gridcell]").len() == 3).await;
    find(&host, "[role=gridcell][tabindex='0']")
        .focus()
        .unwrap();
    press("ArrowRight").await;
    press(" ").await;
    let card = focused().unwrap();
    assert_eq!(card.get_attribute(CARD_INDEX_ATTRIBUTE).unwrap(), "1");
    assert_eq!(card.get_attribute("aria-selected").unwrap(), "true");
    assert!(shows_text(&host, &bar::selected_label(1)));
}

#[wasm_bindgen_test]
async fn an_item_is_inspected_then_picked_and_given_a_note() {
    let api = FakeApi::install();
    api.respond(ITEM_NOTE, |_| Reply::json(json!({ "ok": true })));
    let host = items_page!(api);
    let trigger = find(&row(&host, "Redline"), "[aria-haspopup=dialog]");
    click(&trigger).await;
    let body: HtmlElement = document().body().unwrap();
    let dialog = || find(&body, "dialog[open]");
    assert!(shows_text(&dialog(), "Redline"));
    click(&button(&dialog(), "Close")).await;
    until(|| !exists(&body, "dialog[open]")).await;
    assert_eq!(picked(&host), 0);

    click(&checkbox(&row(&host, "Redline"))).await;
    click(&button(&host, item_note_editor::ADD_LABEL)).await;
    type_text("bought cheap").await;
    click(&button(&host, item_note_editor::SAVE_LABEL)).await;
    until(|| api.calls_to(ITEM_NOTE).len() == 1).await;
    let sent = json!({ "accountId": STEAM_ID_A, "id": "1", "note": "bought cheap" });
    assert_eq!(api.calls_to(ITEM_NOTE)[0].body, Some(sent));
}

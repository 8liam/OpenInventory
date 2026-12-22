//! What can be done on the Storage page.

use super::samples::{CSS, account, answer, named_item, pick, row, rows};
use crate::storage::rule_form::add_rule;
use crate::support::fixtures::{STEAM_ID_A, app_snapshot};
use crate::support::{
    FakeApi, Reply, button, click, exists, find, mount_at, named, press, shows_text, type_text,
    until,
};
use leptos::prelude::*;
use oi_core::copy::storage as copy;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::storage::config::storage_api::{ITEMS, REFRESH, RENAME_UNIT, TRANSFER, TRANSFER_PLAN};
use oi_core::storage::types::StorageUnit;
use oi_web::components::organiser_panel::config::{RUN, dialog};
use oi_web::components::transfer_bar::config as bar;
use oi_web::components::unit_name;
use oi_web::routes::StoragePage;
use oi_web::stores::VIEW_MODE;
use serde_json::json;
use wasm_bindgen_test::wasm_bindgen_test;

fn units() -> Vec<StorageUnit> {
    [("u1", "Unit A", 1), ("u2", "Unit B", 0)]
        .map(|(id, name, item_count)| StorageUnit {
            id: id.to_owned(),
            name: name.to_owned(),
            item_count,
            loaded: true,
        })
        .to_vec()
}

macro_rules! storage_page {
    ($api:ident) => {{
        $api.respond(ITEMS, |_| {
            Reply::json(answer(&[
                named_item("1", "AK-47 | Redline", "u1", "Unit A"),
                named_item("2", "M4A4 | Howl", "inventory", "Inventory"),
            ]))
        });
        VIEW_MODE.set(ItemViewMode::List);
        let host = mount_at("/storage", || {
            view! {
                <style>{CSS}</style>
                <StoragePage />
            }
        })
        .await;
        $api.push(&app_snapshot([account(STEAM_ID_A, units(), 1)]))
            .await;
        until(|| rows(&host).len() == 1).await;
        host
    }};
}

#[wasm_bindgen_test]
async fn items_move_out_of_the_unit_after_a_confirmation() {
    let api = FakeApi::install();
    api.respond(TRANSFER, |_| Reply::json(json!({ "ok": true })));
    let host = storage_page!(api);
    click(&find(&row(&host, "Redline"), "input[type=checkbox]")).await;
    pick(&host, bar::DESTINATION, bar::INVENTORY).await;
    click(&button(&host, bar::MOVE)).await;
    assert!(shows_text(
        &host,
        &bar::confirm(1, "Unit A", bar::INVENTORY)
    ));
    assert!(api.calls_to(TRANSFER).is_empty());
    click(&button(&host, bar::CONFIRM_BUTTON)).await;
    until(|| api.calls_to(TRANSFER).len() == 1).await;
    let sent = json!({
        "accountId": STEAM_ID_A, "from": "u1", "to": "inventory", "itemIds": ["1"],
    });
    assert_eq!(api.calls_to(TRANSFER)[0].body, Some(sent));
    until(|| !shows_text(&host, &bar::selected_label(1))).await;
}

#[wasm_bindgen_test]
async fn switching_unit_drops_the_selection() {
    let api = FakeApi::install();
    let host = storage_page!(api);
    click(&find(&row(&host, "Redline"), "input[type=checkbox]")).await;
    assert!(shows_text(&host, &bar::selected_label(1)));
    click(&button(&host, "Unit B")).await;
    assert!(shows_text(&host, copy::UNIT_EMPTY));
    click(&button(&host, "Unit A")).await;
    assert!(!shows_text(&host, &bar::selected_label(1)));
}

#[wasm_bindgen_test]
async fn a_unit_is_renamed() {
    let api = FakeApi::install();
    api.respond(RENAME_UNIT, |_| Reply::json(json!({ "ok": true })));
    let host = storage_page!(api);
    click(&button(&host, unit_name::EDIT_LABEL)).await;
    type_text("Skins").await;
    press("Enter").await;
    until(|| !api.calls_to(RENAME_UNIT).is_empty()).await;
    let sent = json!({ "accountId": STEAM_ID_A, "unitId": "u1", "name": "Skins" });
    assert_eq!(api.calls_to(RENAME_UNIT)[0].body, Some(sent));
}

#[wasm_bindgen_test]
async fn a_plan_is_made_and_run() {
    let api = FakeApi::install();
    api.respond(TRANSFER_PLAN, |_| Reply::json(json!({ "ok": true })));
    window().local_storage().unwrap().unwrap().clear().unwrap();
    let host = storage_page!(api);
    click(&button(&host, copy::ORGANISE)).await;
    add_rule(&host, "Rifle", "Unit B").await;
    click(&button(&host, RUN)).await;
    click(&named(&host, "input", dialog::ACKNOWLEDGEMENT)).await;
    click(&button(&host, dialog::CONFIRM)).await;
    until(|| api.calls_to(TRANSFER_PLAN).len() == 1).await;
    let body = api.calls_to(TRANSFER_PLAN)[0].body.clone().unwrap();
    let steps = json!([
        { "from": "inventory", "to": "u2", "itemIds": ["2"] },
        { "from": "u1", "to": "u2", "itemIds": ["1"] },
    ]);
    assert_eq!(body, json!({ "accountId": STEAM_ID_A, "steps": steps }));
    click(&button(&host, copy::CLOSE_ORGANISER)).await;
    until(|| rows(&host).len() == 1).await;
    window().local_storage().unwrap().unwrap().clear().unwrap();
}

#[wasm_bindgen_test]
async fn a_failed_reload_says_why_and_a_retry_clears_it() {
    let api = FakeApi::install();
    api.respond(REFRESH, |_| {
        Reply::status(500, json!({ "error": "CS2 is running" }))
    });
    let host = storage_page!(api);
    click(&button(&host, copy::REFRESH_UNITS)).await;
    until(|| shows_text(&host, "CS2 is running")).await;
    api.respond(REFRESH, |_| Reply::json(json!({ "ok": true })));
    click(&button(&host, copy::REFRESH_UNITS)).await;
    until(|| !shows_text(&host, "CS2 is running")).await;
}

#[wasm_bindgen_test]
async fn an_account_without_units_says_so() {
    let api = FakeApi::install();
    api.respond(ITEMS, |_| Reply::json(answer(&[])));
    let host = mount_at("/storage", || view! { <StoragePage /> }).await;
    api.push(&app_snapshot([account(STEAM_ID_A, vec![], 1)]))
        .await;
    until(|| shows_text(&host, copy::NO_UNITS)).await;
    assert!(!exists(&host, "[role=grid]"));
}

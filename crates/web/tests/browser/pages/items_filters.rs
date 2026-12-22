//! The Items page: its search, its filters and what it says when nothing is there.

use super::samples::{CSS, account, answer, named_item, pick, rows};
use crate::client::REVISION_FETCHED;
use crate::support::fixtures::{STEAM_ID_A, STEAM_ID_B, app_snapshot};
use crate::support::{
    FakeApi, Reply, all, button, click, exists, find, go_to, mount_at, named, shows_text, sleep,
    text_of, type_text, until,
};
use leptos::prelude::*;
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::copy::{item_columns, items as copy};
use oi_core::items::types::ItemView;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::storage::config::storage_api::ITEMS;
use oi_core::storage::types::AccountState;
use oi_web::routes::ItemsPage;
use oi_web::stores::VIEW_MODE;
use oi_web::stores::select_account;
use serde_json::json;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::{HtmlElement, HtmlInputElement};

fn items() -> Vec<ItemView> {
    let knife = ItemView {
        category: "Knife".to_owned(),
        account_id: STEAM_ID_B.to_owned(),
        wear: Some(0.0001),
        min_wear: Some(0.0),
        max_wear: Some(0.08),
        ..named_item("2", "Bayonet | Doppler", "inventory", "Inventory")
    };
    vec![
        named_item("1", "AK-47 | Redline", "inventory", "Inventory"),
        knife,
        named_item("3", "AWP | Asiimov", "u1", "Unit A"),
    ]
}

fn bravo() -> AccountState {
    AccountState {
        display_name: Some("Bravo".to_owned()),
        ..account(STEAM_ID_B, vec![], 1)
    }
}

macro_rules! items_page {
    ($api:ident, $url:literal, $accounts:expr) => {{
        VIEW_MODE.set(ItemViewMode::List);
        let host = mount_at($url, || {
            view! {
                <style>{CSS}</style>
                <ItemsPage />
            }
        })
        .await;
        $api.push(&app_snapshot($accounts)).await;
        until(|| !$api.calls_to(ITEMS).is_empty()).await;
        host
    }};
}

fn search(host: &HtmlElement) -> HtmlInputElement {
    find(host, "input[placeholder]").unchecked_into()
}

#[wasm_bindgen_test]
async fn a_link_searches_and_a_new_link_searches_again() {
    let api = FakeApi::install();
    api.respond(ITEMS, |_| Reply::json(answer(&items())));
    let host = items_page!(api, "/items?q=redline", [account(STEAM_ID_A, vec![], 1)]);
    until(|| rows(&host).len() == 1).await;
    assert_eq!(search(&host).value(), "redline");
    search(&host).focus().unwrap();
    type_text("").await;
    until(|| rows(&host).len() == 3).await;
    assert!(window().location().href().unwrap().ends_with("?q=redline"));
    go_to("/items?q=asiimov");
    let event = web_sys::Event::new("popstate").unwrap();
    window().dispatch_event(&event).unwrap();
    until(|| rows(&host).len() == 1).await;
    assert_eq!(search(&host).value(), "asiimov");
}

#[wasm_bindgen_test]
async fn the_type_and_the_highlights_narrow_the_list_and_clear_undoes_it() {
    let api = FakeApi::install();
    api.respond(ITEMS, |_| Reply::json(answer(&items())));
    let host = items_page!(api, "/items", [account(STEAM_ID_A, vec![], 1)]);
    until(|| rows(&host).len() == 3).await;
    pick(&host, item_columns::TYPE, "Rifle").await;
    assert_eq!(rows(&host).len(), 2);
    let highlights = button(&host, copy::HIGHLIGHTS_ONLY);
    click(&highlights).await;
    assert_eq!(highlights.get_attribute("aria-pressed").unwrap(), "true");
    assert!(rows(&host).is_empty());
    assert!(shows_text(&host, copy::NO_HIGHLIGHT_MATCHES));
    click(&button(&host, copy::CLEAR_FILTERS)).await;
    assert_eq!(rows(&host).len(), 3);
    click(&button(&host, copy::HIGHLIGHTS_ONLY)).await;
    assert_eq!(rows(&host).len(), 1);
    assert!(shows_text(&rows(&host)[0], "Doppler"));
}

#[wasm_bindgen_test]
async fn all_accounts_can_be_narrowed_to_one_and_its_places() {
    let api = FakeApi::install();
    api.respond(ITEMS, |_| Reply::json(answer(&items())));
    select_account(ALL_ACCOUNTS);
    let accounts = [account(STEAM_ID_A, vec![], 1), bravo()];
    let host = items_page!(api, "/items", accounts);
    until(|| rows(&host).len() == 3).await;
    let columns = all(&host, "[role=columnheader]");
    assert!(columns.iter().any(|column| shows_text(column, "Account")));
    // A search looks through account names too.
    search(&host).focus().unwrap();
    type_text("bravo").await;
    until(|| rows(&host).len() == 1).await;
    type_text("").await;
    until(|| rows(&host).len() == 3).await;
    pick(&host, copy::ACCOUNT_FILTER_LABEL, "Alpha").await;
    assert_eq!(rows(&host).len(), 2);
    pick(&host, item_columns::LOCATION, "Unit A").await;
    assert_eq!(rows(&host).len(), 1);
    // Another account has other places, so that filter starts over.
    pick(&host, copy::ACCOUNT_FILTER_LABEL, "Bravo").await;
    let location = named(&host, "[role=combobox]", item_columns::LOCATION);
    assert!(shows_text(&location, copy::ALL_LOCATIONS));
    assert!(shows_text(&rows(&host)[0], "Doppler"));
}

#[wasm_bindgen_test]
async fn an_empty_account_and_a_failed_load_say_so() {
    let api = FakeApi::install();
    api.respond(ITEMS, |_| Reply::json(answer(&[])));
    let host = items_page!(api, "/items", [account(STEAM_ID_A, vec![], 1)]);
    until(|| shows_text(&host, copy::NO_ITEMS)).await;
    drop(host);
    drop(api);
    let api = FakeApi::install();
    api.respond(ITEMS, |_| {
        Reply::status(400, json!({ "error": "no such thing" }))
    });
    let host = items_page!(api, "/items", [account(STEAM_ID_A, vec![], 1)]);
    until(|| shows_text(&host, "no such thing")).await;
    assert!(!exists(&host, "[role=grid]"));
}

#[wasm_bindgen_test]
async fn a_refetch_leaves_the_rows_of_unchanged_items_alone() {
    let api = FakeApi::install();
    let changed = std::rc::Rc::new(std::cell::Cell::new(false));
    let price = std::rc::Rc::clone(&changed);
    api.respond(ITEMS, move |_| {
        let mut items = items();
        if price.get() {
            items[0].price = Some(99.0);
        }
        Reply::json(answer(&items))
    });
    let host = items_page!(api, "/items", [account(STEAM_ID_A, vec![], 1)]);
    until(|| rows(&host).len() == 3).await;
    let before = super::samples::row(&host, "Asiimov");
    changed.set(true);
    api.push(&app_snapshot([account(STEAM_ID_A, vec![], 2)]))
        .await;
    sleep(REVISION_FETCHED).await;
    until(|| shows_text(&host, "99.00")).await;
    // Dearer than the rest now, so it moved to the top; the others kept their elements.
    assert!(text_of(&rows(&host)[0]).contains("Redline"));
    assert!(super::samples::row(&host, "Asiimov") == before);
}

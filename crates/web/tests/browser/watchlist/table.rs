//! `watchlist-table.test.tsx`, ported.

use crate::data_table::samples::CSS;
use crate::sample_pages::parsed;
use crate::support::{
    FakeApi, Reply, all, button, click, exists, find, focused, mount, named, settle, shows_text,
    text_of, until,
};
use leptos::prelude::*;
use oi_core::watchlist::types::WatchlistResponse;
use oi_web::components::watchlist_table::WatchlistTable;
use serde_json::json;
use std::sync::Arc;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlElement;

const AK: &str = "AK-47 | Redline (Field-Tested)";
const REMOVE: &str = "/api/watchlist/remove";
const REMOVE_AK: &str = "Remove AK-47 | Redline (Field-Tested) from the watchlist";

/// The three items whose price, change and scope the tests are about.
fn watchlist() -> WatchlistResponse {
    let mut response: WatchlistResponse = parsed("watchlist");
    response.entries.truncate(3);
    response
}

macro_rules! mount_table {
    ($watchlist:expr, $on_removed:expr) => {
        mount(move || {
            view! {
                <style>{CSS}</style>
                <WatchlistTable watchlist=$watchlist on_removed=$on_removed />
            }
        })
        .await
    };
    () => {
        mount_table!(Arc::new(watchlist()), |_| ())
    };
}

fn rows(host: &HtmlElement) -> Vec<String> {
    let rows = all(host, "[role=row]").into_iter().skip(1);
    rows.map(|row| text_of(&row)).collect()
}

fn row(host: &HtmlElement, name: &str) -> HtmlElement {
    let mut rows = all(host, "[role=row]").into_iter();
    rows.find(|row| shows_text(row, name)).unwrap()
}

fn headers(host: &HtmlElement) -> Vec<String> {
    let headers = all(host, "[role=columnheader]");
    headers.iter().map(|header| text_of(header)).collect()
}

#[wasm_bindgen_test]
async fn it_starts_sorted_by_price_high_to_low() {
    let _api = FakeApi::install();
    let host = mount_table!();
    assert_eq!(
        headers(&host),
        ["Item", "Price", "Change since added", "Owned", "Actions"]
    );
    let rows = rows(&host);
    assert_eq!(rows.len(), 3);
    assert!(rows[0].contains("Asiimov") && rows[0].contains("$50.00"));
    assert!(rows[1].contains("Howl"));
    assert!(rows[2].contains("Redline"));
}

#[wasm_bindgen_test]
async fn it_shows_the_change_when_the_scope_matches_and_why_not_otherwise() {
    let _api = FakeApi::install();
    let host = mount_table!();
    assert!(shows_text(&row(&host, "Redline"), "+$4.00"));
    assert!(shows_text(&row(&host, "Asiimov"), "-$10.00"));
    let reason =
        "Added while pricing in EUR on Steam Market (24h average). Switch back to see the change.";
    let cell = find(&row(&host, "Howl"), &format!("[title='{reason}']"));
    assert_eq!(text_of(&cell), format!("—{reason}"));
}

#[wasm_bindgen_test]
async fn sorting_by_change_puts_the_biggest_gain_first_and_unknown_changes_last() {
    let _api = FakeApi::install();
    let host = mount_table!();
    click(&button(&host, "Change since added")).await;
    let rows = rows(&host);
    assert!(rows[0].contains("Redline"));
    assert!(rows[1].contains("Asiimov"));
    assert!(rows[2].contains("Howl"));
}

#[wasm_bindgen_test]
async fn remove_posts_the_item_once_and_reports_it() {
    let api = FakeApi::install();
    let removed = RwSignal::new(Vec::<String>::new());
    let host = mount_table!(Arc::new(watchlist()), move |name| removed
        .update(|removed| removed.push(name)));
    let remove = button(&host, REMOVE_AK);
    remove.click();
    remove.click();
    until(|| !removed.read_untracked().is_empty()).await;
    assert_eq!(removed.get_untracked(), [AK]);
    let calls = api.calls_to(REMOVE);
    assert_eq!(calls.len(), 1);
    assert_eq!(calls[0].body, Some(json!({ "marketHashName": AK })));
}

#[wasm_bindgen_test]
async fn a_removed_item_that_comes_back_has_a_working_remove_button() {
    let _api = FakeApi::install();
    let list = RwSignal::new(Arc::new(watchlist()));
    let host = mount_table!(list, |_| ());
    click(&button(&host, REMOVE_AK)).await;
    let disabled = || button(&host, REMOVE_AK).has_attribute("disabled");
    assert!(disabled());
    // A refetch that still has it, with another price, does not offer to remove it twice.
    let mut dearer = watchlist();
    dearer.entries[0].item.price = Some(13.0);
    list.set(Arc::new(dearer));
    settle().await;
    assert!(shows_text(&row(&host, "Redline"), "$13.00"));
    assert!(disabled());
    let mut without = watchlist();
    without.entries.remove(0);
    list.set(Arc::new(without));
    settle().await;
    assert_eq!(rows(&host).len(), 2);
    list.set(Arc::new(watchlist()));
    settle().await;
    assert!(!disabled());
}

#[wasm_bindgen_test]
async fn a_failed_remove_says_why_and_enables_the_button_again() {
    let api = FakeApi::install();
    api.respond(REMOVE, |_| {
        Reply::status(404, json!({ "error": "Not watched" }))
    });
    let host = mount_table!();
    click(&button(&host, REMOVE_AK)).await;
    until(|| exists(&host, "[role=alert]")).await;
    assert_eq!(
        text_of(&find(&host, "[role=alert]")),
        "Couldn't remove AK-47 | Redline (Field-Tested). Not watched"
    );
    assert!(!button(&host, REMOVE_AK).has_attribute("disabled"));
}

#[wasm_bindgen_test]
async fn a_refetch_that_says_the_same_keeps_the_rows() {
    let _api = FakeApi::install();
    let list = RwSignal::new(Arc::new(watchlist()));
    let host = mount_table!(list, |_| ());
    let remove = named(&host, "button", REMOVE_AK);
    remove.focus().unwrap();
    list.set(Arc::new(watchlist()));
    settle().await;
    assert_eq!(focused(), Some(remove));
}

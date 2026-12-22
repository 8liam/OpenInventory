//! `watchlist-search.test.tsx`, ported.

use crate::sample_pages::{sample, server};
use crate::support::{
    FakeApi, Gate, Reply, button, click, exists, find, focused, maybe, mount, press, settle,
    shows_text, sleep, text_of, type_text, until,
};
use leptos::prelude::*;
use oi_web::components::watchlist_search::WatchlistSearch;
use serde_json::json;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::HtmlInputElement;

const SEARCH: &str = "/api/watchlist/search";
const ADD: &str = "/api/watchlist/add";
const ADD_AK: &str = "Add AK-47 | Redline (Field-Tested) to the watchlist";
const AWP: &str = "AWP | Asiimov (Field-Tested)";
const ADD_AWP: &str = "Add AWP | Asiimov (Field-Tested) to the watchlist";
const AWP_ADDED: &str = "AWP | Asiimov (Field-Tested) is on the watchlist";

type Watched = RwSignal<Arc<HashSet<String>>>;

fn list(names: &[&str]) -> Arc<HashSet<String>> {
    Arc::new(names.iter().map(|&name| name.to_owned()).collect())
}

macro_rules! mount_search {
    ($watched:expr, $on_added:expr) => {
        mount(move || {
            view! {
                <WatchlistSearch
                    currency="USD"
                    marketplace="steam"
                    watched=$watched
                    on_added=$on_added
                />
            }
        })
        .await
    };
    ($watched:expr) => {
        mount_search!($watched, |_| ())
    };
}

/// Types a query and waits for its results.
macro_rules! search {
    ($host:expr, $query:expr) => {
        click(&find(&$host, "input")).await;
        type_text($query).await;
        until(|| exists(&$host, "ul")).await;
    };
}

fn has(host: &web_sys::Element, label: &str) -> bool {
    maybe(host, &format!("[aria-label='{label}']")).is_some()
}

fn api() -> FakeApi {
    server(&[(SEARCH, "found")])
}

#[wasm_bindgen_test]
async fn it_asks_for_more_characters_and_does_not_search_below_the_minimum() {
    let api = api();
    let host = mount_search!(list(&[]));
    click(&find(&host, "input")).await;
    type_text("a").await;
    assert!(shows_text(&host, "Type at least 2 characters to search."));
    // Spaces around it do not make it longer.
    type_text(" a ").await;
    sleep(Duration::from_millis(300)).await;
    assert!(api.calls().is_empty());
    type_text("  ").await;
    assert!(!shows_text(&host, "Type at least"));
}

#[wasm_bindgen_test]
async fn it_searches_once_typing_pauses_and_lists_results_with_prices() {
    let api = api();
    let host = mount_search!(list(&[]));
    click(&find(&host, "input")).await;
    for typed in ["re", "red", "redline & more "] {
        type_text(typed).await;
        assert!(shows_text(&host, "Searching"));
    }
    until(|| exists(&host, "ul[aria-label='Search results']")).await;
    let paths: Vec<String> = api.calls().into_iter().map(|call| call.path).collect();
    assert_eq!(
        paths,
        ["/api/watchlist/search?q=redline+%26+more&currency=USD&marketplace=steam"]
    );
    assert!(shows_text(&host, "$12.50"));
    assert!(shows_text(&host, "No price"));
    assert_eq!(text_of(&find(&host, "[aria-live=polite]")), "2 results");
}

#[wasm_bindgen_test]
async fn an_answer_to_an_older_query_is_dropped() {
    let api = api();
    let gate = Gate::new();
    let held = gate.clone();
    api.respond("/api/watchlist/search?q=slow", move |_| {
        Reply::json(sample("foundNothing")).after(&held)
    });
    let host = mount_search!(list(&[]));
    click(&find(&host, "input")).await;
    type_text("slow").await;
    until(|| api.calls().len() == 1).await;
    search!(host, "quick");
    assert!(api.calls()[0].aborted());
    gate.open().await;
    assert!(exists(&host, "ul"));
}

#[wasm_bindgen_test]
async fn watched_results_show_as_added() {
    let _api = api();
    let host = mount_search!(list(&["AK-47 | Redline (Field-Tested)"]));
    search!(host, "ak");
    assert!(!has(&host, ADD_AK));
    assert!(shows_text(&host, "Added"));
    assert!(has(&host, ADD_AWP));
}

#[wasm_bindgen_test]
async fn add_posts_the_item_in_the_current_scope_then_shows_it_as_added() {
    let api = api();
    let gate = Gate::new();
    let held = gate.clone();
    api.respond(ADD, move |_| Reply::json(json!({})).after(&held));
    let added = RwSignal::new(Vec::<String>::new());
    let host = mount_search!(list(&[]), move |name| added
        .update(|added| added.push(name)));
    search!(host, "awp");
    let add = button(&host, ADD_AWP);
    click(&add).await;
    assert_eq!(text_of(&add), "Adding");
    // Pressing it again meanwhile does nothing.
    click(&add).await;
    gate.open().await;
    until(|| !added.read_untracked().is_empty()).await;
    assert_eq!(added.get_untracked(), [AWP]);
    let calls = api.calls_to(ADD);
    assert_eq!(calls.len(), 1);
    assert_eq!(
        calls[0].body,
        Some(json!({ "marketHashName": AWP, "currency": "USD", "marketplace": "steam" }))
    );
    // The button is the same one, so it keeps focus as it flips to "Added".
    assert_eq!(add.get_attribute("aria-label").as_deref(), Some(AWP_ADDED));
    assert_eq!(add.get_attribute("aria-disabled").as_deref(), Some("true"));
    assert_eq!(focused(), Some(add.clone()));
    click(&add).await;
    assert_eq!(api.calls_to(ADD).len(), 1);
}

#[wasm_bindgen_test]
async fn a_failed_add_says_why_and_keeps_the_button() {
    let api = api();
    api.respond(ADD, |_| {
        Reply::status(400, json!({ "error": "Watchlist full" }))
    });
    let host = mount_search!(list(&[]));
    search!(host, "awp");
    click(&button(&host, ADD_AWP)).await;
    until(|| exists(&host, "[role=alert]")).await;
    assert_eq!(
        text_of(&find(&host, "[role=alert]")),
        "Couldn't add AWP | Asiimov (Field-Tested). Watchlist full"
    );
    let add = button(&host, ADD_AWP);
    assert_eq!(add.get_attribute("aria-disabled").as_deref(), Some("false"));
}

#[wasm_bindgen_test]
async fn a_failed_search_shows_the_error_inline() {
    let api = FakeApi::install();
    api.respond(SEARCH, |_| Reply::status(500, json!({ "error": "Boom" })));
    let host = mount_search!(list(&[]));
    click(&find(&host, "input")).await;
    type_text("redline").await;
    until(|| exists(&host, "[role=alert]")).await;
    assert_eq!(text_of(&find(&host, "[role=alert]")), "Search failed. Boom");
}

#[wasm_bindgen_test]
async fn an_item_added_then_removed_can_be_added_again() {
    let _api = api();
    let watched: Watched = RwSignal::new(list(&[]));
    let host = mount_search!(watched);
    search!(host, "awp");
    click(&button(&host, ADD_AWP)).await;
    until(|| has(&host, AWP_ADDED)).await;
    watched.set(list(&[AWP]));
    settle().await;
    assert!(has(&host, AWP_ADDED));
    watched.set(list(&[]));
    settle().await;
    assert!(has(&host, ADD_AWP));
}

#[wasm_bindgen_test]
async fn an_item_removed_before_the_list_refetched_does_not_stay_added() {
    let _api = api();
    let watched: Watched = RwSignal::new(list(&[]));
    let host = mount_search!(watched);
    search!(host, "awp");
    click(&button(&host, ADD_AWP)).await;
    until(|| has(&host, AWP_ADDED)).await;
    // The only refetch that lands already lacks the item, because it was removed meanwhile.
    watched.set(list(&[]));
    settle().await;
    assert!(has(&host, ADD_AWP));
}

#[wasm_bindgen_test]
async fn escape_clears_the_query() {
    let _api = api();
    let host = mount_search!(list(&[]));
    search!(host, "redline");
    press("Escape").await;
    let input: HtmlInputElement = find(&host, "input").unchecked_into();
    assert_eq!(input.value(), "");
    assert!(!exists(&host, "ul"));
}

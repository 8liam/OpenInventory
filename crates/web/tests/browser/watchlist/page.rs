//! What ties the watchlist page's parts together: when it fetches its list again.

use crate::sample_pages::{open_page, sample, server};
use crate::support::fixtures::{STEAM_ID_A, account_state, app_snapshot, storage_snapshot};
use crate::support::{Reply, button, click, exists, find, maybe, shows_text, type_text, until};
use leptos::prelude::*;
use oi_core::storage::types::{AccountState, StorageSnapshot};
use oi_web::routes::WatchlistPage;
use serde_json::json;
use std::cell::Cell;
use std::rc::Rc;
use wasm_bindgen_test::wasm_bindgen_test;

const LIST: &str = "/api/watchlist?";
const AWP: &str = "AWP | Asiimov (Field-Tested)";

#[wasm_bindgen_test]
async fn an_add_and_a_removal_fetch_the_list_again() {
    let api = server(&[("/api/watchlist/search", "found")]);
    let watched = Rc::new(Cell::new(false));
    let (listing, adding, removing) = (watched.clone(), watched.clone(), watched.clone());
    api.respond(LIST, move |_| {
        let name = if listing.get() {
            "watchlist"
        } else {
            "emptyWatchlist"
        };
        Reply::json(sample(name))
    });
    api.respond("/api/watchlist/add", move |_| {
        adding.set(true);
        Reply::json(json!({}))
    });
    api.respond("/api/watchlist/remove", move |_| {
        removing.set(false);
        Reply::json(json!({}))
    });
    let host = open_page(&api, "/watchlist", || view! { <WatchlistPage /> }).await;
    until(|| shows_text(&host, "Nothing on your watchlist yet")).await;
    click(&find(&host, "input")).await;
    type_text("awp").await;
    until(|| exists(&host, "ul button")).await;
    click(&button(&host, &format!("Add {AWP} to the watchlist"))).await;
    let remove = format!("[aria-label='Remove {AWP} from the watchlist']");
    until(|| exists(&host, "[role=grid]")).await;
    button(&host, &format!("{AWP} is on the watchlist"));
    // The table draws rows only where it has room, so press the button wherever it is.
    if let Some(remove) = maybe(&host, &remove) {
        click(&remove).await;
        until(|| shows_text(&host, "Nothing on your watchlist yet")).await;
        button(&host, &format!("Add {AWP} to the watchlist"));
    } else {
        panic!("no row for {AWP}");
    }
}

#[wasm_bindgen_test]
async fn a_push_from_any_account_fetches_it_again_even_one_that_counts_down() {
    let api = server(&[("/api/watchlist", "emptyWatchlist")]);
    let _host = open_page(&api, "/watchlist", || view! { <WatchlistPage /> }).await;
    until(|| api.calls_to(LIST).len() == 1).await;
    for revision in [7, 3] {
        // The debounce counts from the last push; let the fetch it leads to arrive.
        let before = api.calls_to(LIST).len();
        let account = AccountState {
            snapshot: StorageSnapshot {
                revision,
                ..storage_snapshot()
            },
            ..account_state(STEAM_ID_A)
        };
        api.push(&app_snapshot([account])).await;
        until(|| api.calls_to(LIST).len() == before + 1).await;
    }
}

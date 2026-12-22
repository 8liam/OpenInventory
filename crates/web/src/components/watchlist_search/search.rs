use super::config::DEBOUNCE;
use crate::client::{Abort, get_json};
use crate::dom::{Guard, timeout};
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::copy::watchlist::search_failed;
use oi_core::storage::config::storage_api::WATCHLIST_SEARCH;
use oi_core::utils::js_text::js_trim;
use oi_core::watchlist::config::SEARCH_MIN_LENGTH;
use oi_core::watchlist::types::WatchlistSearchResponse;
use url::form_urlencoded;

/// What the result area shows for the current query.
#[derive(Clone, Debug, PartialEq)]
pub enum SearchState {
    Idle,
    Loading,
    Error(String),
    Ready(WatchlistSearchResponse),
}

/// Searches the market catalog for `query` once typing pauses. Search results aren't cached or
/// retried like page loads: each query is fetched once and a failure shows inline.
pub fn use_watchlist_search(
    query: Signal<String>,
    currency: Signal<String>,
    marketplace: Signal<String>,
) -> Memo<SearchState> {
    // The request in question, and none while the query is too short to search for.
    let path = Memo::new(move |_| {
        let query = query.read();
        let query = js_trim(&query);
        if query.encode_utf16().count() < SEARCH_MIN_LENGTH {
            return None;
        }
        let parameters = form_urlencoded::Serializer::new(String::new())
            .append_pair("q", query)
            .append_pair("currency", &currency.read())
            .append_pair("marketplace", &marketplace.read())
            .finish();
        Some(format!("{WATCHLIST_SEARCH}?{parameters}"))
    });
    let answer = RwSignal::new((String::new(), SearchState::Idle));
    Effect::new(move |_| {
        let Some(path) = path.get() else { return };
        let abort = Abort::new();
        let signal = abort.signal();
        abort.until_cleanup();
        timeout(DEBOUNCE, move || {
            spawn_local(async move {
                let result = get_json(&path, signal.as_ref()).await;
                // The query moved on, or the page went away.
                if signal.is_none_or(|signal| signal.aborted()) {
                    return;
                }
                let state = match result {
                    Ok(response) => SearchState::Ready(response),
                    Err(error) => SearchState::Error(search_failed(&error.to_string())),
                };
                answer.set((path, state));
            });
        })
        .until_cleanup();
    });
    Memo::new(move |_| {
        let Some(path) = path.get() else {
            return SearchState::Idle;
        };
        let answer = answer.read();
        if answer.0 == path {
            answer.1.clone()
        } else {
            SearchState::Loading
        }
    })
}

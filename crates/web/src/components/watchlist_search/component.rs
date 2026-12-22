use super::config::{CLEAR_KEY, ERROR_CLASS, INPUT_CLASS, LIST_CLASS, NOTE_CLASS};
use super::result::{SearchResult, Watching};
use super::search::{SearchState, use_watchlist_search};
use crate::client::post_json;
use crate::dom::{controlled_input, use_id};
use crate::view::keyed;
use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::copy::watchlist as copy;
use oi_core::storage::config::storage_api::WATCHLIST_ADD;
use oi_core::utils::js_text::js_trim;
use oi_core::watchlist::config::{SEARCH_MAX_LENGTH, SEARCH_MIN_LENGTH};
use oi_core::watchlist::types::{WatchlistAddRequest, WatchlistCatalogItem};
use std::collections::HashSet;
use std::sync::Arc;

type Names = HashSet<String>;

/// Names marked "Added" as soon as the server accepted them, before the list refetches. They
/// count only while the list is the one they were added to: any refetched list replaces them, so
/// an add then a quick remove can't leave "Added" stuck. Re-adding is a no-op on the server if a
/// mark clears early.
#[derive(Default)]
struct JustAdded {
    list: Arc<Names>,
    names: Names,
}

impl JustAdded {
    fn mark(&mut self, list: Arc<Names>, name: String) {
        if !Arc::ptr_eq(&self.list, &list) {
            self.names.clear();
            self.list = list;
        }
        self.names.insert(name);
    }

    fn holds(&self, list: &Arc<Names>, name: &str) -> bool {
        Arc::ptr_eq(&self.list, list) && self.names.contains(name)
    }
}

/// Finds market items by name and adds them to the watchlist, priced in the current settings.
#[component]
pub fn WatchlistSearch(
    /// Settings scope the search prices in and the add records its price under.
    #[prop(into)]
    currency: Signal<String>,
    #[prop(into)] marketplace: Signal<String>,
    /// Market hash names already on the watchlist; their results show as added. Every refetched
    /// list comes in an `Arc` of its own, even one that says the same.
    #[prop(into)]
    watched: Signal<Arc<Names>>,
    /// Called after the server accepts an add, so the page can refetch the list.
    #[prop(into)]
    on_added: Callback<String>,
) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let adding = RwSignal::new(Names::new());
    let just_added = RwSignal::new(JustAdded::default());
    let add_error = RwSignal::new(None::<String>);
    let search = use_watchlist_search(query.into(), currency, marketplace);
    let status_id = use_id();

    let add = Callback::new(move |name: String| {
        adding.update(|adding| {
            adding.insert(name.clone());
        });
        add_error.set(None);
        let request = WatchlistAddRequest {
            market_hash_name: name.clone(),
            currency: currency.get_untracked(),
            marketplace: marketplace.get_untracked(),
        };
        spawn_local(async move {
            let result = post_json(WATCHLIST_ADD, &request).await;
            // The page may be gone by now.
            let Some(list) = watched.try_get_untracked() else {
                return;
            };
            match result {
                Ok(()) => {
                    just_added.update(|marks| marks.mark(list, name.clone()));
                    on_added.run(name.clone());
                }
                Err(failure) => {
                    add_error.set(Some(copy::add_failed(&name, &failure.to_string())));
                }
            }
            adding.update(|adding| {
                adding.remove(&name);
            });
        });
    });
    let watching = move |name: &str| {
        let watched = watched.read();
        if watched.contains(name) || just_added.read().holds(&watched, name) {
            Watching::Yes
        } else if adding.read().contains(name) {
            Watching::Adding
        } else {
            Watching::No
        }
    };

    let on_key_down = move |event: KeyboardEvent| {
        if event.key() == CLEAR_KEY && !query.read_untracked().is_empty() {
            event.prevent_default();
            query.set(String::new());
        }
    };
    let status = move || {
        let (class, text) = match &*search.read() {
            SearchState::Idle if !js_trim(&query.read()).is_empty() => {
                (NOTE_CLASS, copy::search_hint(SEARCH_MIN_LENGTH))
            }
            SearchState::Loading => (NOTE_CLASS, copy::SEARCHING.to_owned()),
            SearchState::Ready(found) if found.results.is_empty() => {
                (NOTE_CLASS, copy::NO_RESULTS.to_owned())
            }
            SearchState::Ready(found) => ("sr-only", copy::result_count(found.results.len())),
            SearchState::Idle | SearchState::Error(_) => return None,
        };
        Some(view! { <p class=class>{text}</p> })
    };
    let alert = |message: String| {
        view! {
            <p role="alert" class=ERROR_CLASS>
                {message}
            </p>
        }
    };
    let search_alert = move || match &*search.read() {
        SearchState::Error(message) => Some(alert(message.clone())),
        _ => None,
    };
    let found = Memo::new(move |_| match &*search.read() {
        SearchState::Ready(found) => found.results.clone(),
        _ => Vec::new(),
    });
    let found_currency = Memo::new(move |_| match &*search.read() {
        SearchState::Ready(found) => found.currency.clone(),
        _ => String::new(),
    });
    let any_found = Memo::new(move |_| !found.read().is_empty());
    let row = move |result: Signal<WatchlistCatalogItem>| {
        let watching = Memo::new(move |_| watching(&result.read().market_hash_name));
        view! {
            <SearchResult
                result=result
                currency=found_currency.into()
                watching=watching.into()
                on_add=add
            />
        }
    };
    let list = move || {
        any_found.get().then(|| {
            view! {
                <ul aria-label=copy::RESULTS_LABEL class=LIST_CLASS>
                    {keyed(found.into(), |_, result| result.market_hash_name.clone(), row)}
                </ul>
            }
        })
    };
    view! {
        <div>
            <input
                type="search"
                value=query
                prop:value=query
                on:input=controlled_input(
                    query.into(),
                    Callback::new(move |text| query.set(text)),
                )
                on:keydown=on_key_down
                placeholder=copy::SEARCH_PLACEHOLDER
                aria-label=copy::SEARCH_LABEL
                aria-describedby=status_id
                maxlength=SEARCH_MAX_LENGTH
                class=INPUT_CLASS
            />
            <div id=status_id aria-live="polite">
                {status}
            </div>
            {search_alert}
            {move || add_error.get().map(alert)}
            {list}
        </div>
    }
}

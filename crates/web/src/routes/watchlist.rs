use crate::client::{
    RemoteData, RemoteStatus, use_app_snapshot, use_remote_data, use_restore_focus_on_recovery,
};
use crate::components::empty_state::EmptyState;
use crate::components::load_error::LoadError;
use crate::components::page_header::PageHeader;
use crate::components::watchlist_search::WatchlistSearch;
use crate::components::watchlist_table::WatchlistTable;
use crate::icons;
use crate::signals::latest;
use crate::stores::SETTINGS;
use leptos::prelude::*;
use oi_core::copy::{common, watchlist as copy};
use oi_core::settings::types::Settings;
use oi_core::storage::config::storage_api::WATCHLIST;
use oi_core::watchlist::types::WatchlistResponse;
use std::collections::HashSet;
use std::sync::Arc;

/// When the list was last asked for, and why.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Refetches {
    /// Only ever grows, so a snapshot's revision going down and an edit can't cancel out.
    count: u64,
    revision: u64,
    edits: u64,
}

/// Market items to keep an eye on, owned or not.
#[component]
pub fn WatchlistPage() -> impl IntoView {
    // The watchlist is global, so it refetches on any account's push (owned counts move) and
    // after this page adds or removes an entry, since the server pushes nothing for those.
    let app = use_app_snapshot();
    let revision = Memo::new(move |_| {
        let app = app.read();
        let accounts = app.accounts.iter();
        app.revision
            + accounts
                .map(|account| account.snapshot.revision)
                .sum::<u64>()
    });
    let edits = RwSignal::new(0u64);
    let refetches = Memo::new(move |previous: Option<&Refetches>| {
        let (revision, edits) = (revision.get(), edits.get());
        let count = match previous {
            None => 0,
            Some(last) if (last.revision, last.edits) == (revision, edits) => last.count,
            Some(last) => last.count + 1,
        };
        Refetches {
            count,
            revision,
            edits,
        }
    });
    let path = Memo::new(|_| {
        let prices = SETTINGS.with(Settings::price_query);
        Some(format!("{WATCHLIST}?{prices}"))
    });
    let watchlist =
        use_remote_data::<WatchlistResponse>(path, Signal::derive(move || refetches.read().count));
    use_restore_focus_on_recovery(watchlist.status());
    let edited = Callback::new(move |_: String| edits.update(|edits| *edits += 1));
    let watched = Memo::new_with_compare(
        move |_| {
            let data = watchlist.data();
            let names: HashSet<String> = match &*data.read() {
                RemoteData::Ready(watchlist) => {
                    let entries = watchlist.entries.iter();
                    let names = entries.map(|entry| entry.item.market_hash_name.clone());
                    names.collect()
                }
                _ => HashSet::new(),
            };
            Arc::new(names)
        },
        // Every response counts as a new list, even one that says the same.
        |_, _| true,
    );
    let any = Memo::new(move |_| !watched.read().is_empty());
    let body = move || match watchlist.status().get() {
        RemoteStatus::Loading => {
            view! { <p class="text-sm text-muted-foreground">{common::LOADING}</p> }.into_any()
        }
        RemoteStatus::Error => view! {
            <LoadError
                message=watchlist.message()
                on_retry=watchlist.retry()
                retrying=watchlist.retrying()
            />
        }
        .into_any(),
        RemoteStatus::Ready if any.get() => latest(watchlist.ready())
            .map(|watchlist| view! { <WatchlistTable watchlist=watchlist on_removed=edited /> })
            .into_any(),
        RemoteStatus::Ready => view! {
            <EmptyState icon=&icons::EYE title=copy::EMPTY_TITLE body=copy::EMPTY_BODY />
        }
        .into_any(),
    };
    let setting = |name: fn(&Settings) -> &'static str| {
        Signal::derive(move || SETTINGS.with(name).to_owned())
    };
    view! {
        <PageHeader title=copy::PAGE_TITLE description=copy::PAGE_DESCRIPTION />
        <WatchlistSearch
            currency=setting(|settings| settings.currency.as_str())
            marketplace=setting(|settings| settings.marketplace.as_str())
            watched=watched
            on_added=edited
        />
        <div class="flex min-h-0 flex-1 flex-col">{body}</div>
    }
}

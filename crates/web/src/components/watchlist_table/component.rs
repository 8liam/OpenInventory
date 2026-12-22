use super::columns::{compact_layout, wide_columns};
use super::config::{ERROR_CLASS, INITIAL_SORT, WIDE_ROW_HEIGHT};
use super::rows::{WatchRow, watch_rows};
use crate::client::post_json;
use crate::components::data_table::DataTable;
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::copy::watchlist::remove_failed;
use oi_core::storage::config::storage_api::WATCHLIST_REMOVE;
use oi_core::watchlist::types::{WatchlistRemoveRequest, WatchlistResponse};
use std::sync::Arc;

/// Watched market items: their price, how it moved since they were added, and how many are owned.
#[component]
pub fn WatchlistTable(
    #[prop(into)] watchlist: Signal<Arc<WatchlistResponse>>,
    /// Called after the server accepts a removal, so the page can refetch the list.
    #[prop(into)]
    on_removed: Callback<String>,
) -> impl IntoView {
    let error = RwSignal::new(None::<String>);
    let remove = Callback::new(move |row: Arc<WatchRow>| {
        // A second click can come before the button is drawn disabled.
        if row.removing.get_untracked() {
            return;
        }
        row.removing.set(true);
        error.set(None);
        let request = WatchlistRemoveRequest {
            market_hash_name: row.name().to_owned(),
        };
        spawn_local(async move {
            match post_json(WATCHLIST_REMOVE, &request).await {
                Ok(()) => drop(on_removed.try_run(request.market_hash_name)),
                Err(failure) => {
                    let message = remove_failed(row.name(), &failure.to_string());
                    error.try_set(Some(message));
                    row.removing.set(false);
                }
            }
        });
    });
    // The table tells rows apart by identity, which `watch_rows` keeps where nothing changed.
    let rows = Memo::new_with_compare(
        move |previous| watch_rows(previous, &watchlist.read()),
        |_, _| true,
    );
    let alert = move || {
        error.get().map(|message| {
            view! {
                <p role="alert" class=ERROR_CLASS>
                    {message}
                </p>
            }
        })
    };
    view! {
        {alert}
        <DataTable
            rows=rows
            columns=Signal::stored(wide_columns(remove))
            compact=compact_layout(remove)
            row_key=|row: &WatchRow| row.name().to_owned()
            row_height=WIDE_ROW_HEIGHT
            initial_sort=INITIAL_SORT
        />
    }
}

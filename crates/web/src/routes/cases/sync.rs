use crate::client::{post_json, use_page_visible, use_single_account_id};
use crate::dom::{Guard, interval};
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::cases::config::POLL_INTERVAL;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::AccountScoped;

/// Asking the server to read the account's history, and how the last request went.
#[derive(Clone, Copy)]
pub struct HistorySync {
    pub start: Callback<()>,
    pub pending: Signal<bool>,
    pub error: Signal<Option<String>>,
}

/// Starts history syncs, and bumps `reload` to fetch the page again: once a sync has started and,
/// while one is `running`, every few seconds.
pub fn use_history_sync(running: Signal<bool>, reload: RwSignal<u64>) -> HistorySync {
    let account_id = use_single_account_id();
    let visible = use_page_visible();
    let pending = RwSignal::new(false);
    let error = RwSignal::new(None::<String>);

    // The server reads history in the background; poll for progress while it runs.
    let polling = Memo::new(move |_| running.get() && visible.get());
    Effect::new(move |_| {
        if polling.get() {
            interval(POLL_INTERVAL, move || reload.update(|count| *count += 1)).until_cleanup();
        }
    });

    let start = Callback::new(move |()| {
        let Some(account_id) = account_id.get_untracked() else {
            return;
        };
        pending.set(true);
        error.set(None);
        spawn_local(async move {
            let outcome = post_json(storage_api::CASES_SYNC, &AccountScoped { account_id }).await;
            // The page may be gone by now, and its signals with it.
            match outcome {
                Ok(()) => drop(reload.try_update(|count| *count += 1)),
                Err(failure) => drop(error.try_set(Some(failure.to_string()))),
            }
            pending.try_set(false);
        });
    });
    HistorySync {
        start,
        pending: pending.into(),
        error: error.into(),
    }
}

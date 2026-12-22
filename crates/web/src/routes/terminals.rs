use crate::client::{
    RemoteData, RemoteStatus, use_remote_data, use_restore_focus_on_recovery, use_scoped_path,
    use_single_account_label, use_storage_snapshot,
};
use crate::components::load_error::LoadError;
use crate::components::page_header::PageHeader;
use crate::components::terminal_list::TerminalList;
use crate::stores::SETTINGS;
use leptos::prelude::*;
use oi_core::copy::{common, terminal as copy};
use oi_core::items::types::InventoryResponse;
use oi_core::settings::types::Settings;
use oi_core::storage::config::storage_api::ITEMS;

const NOTE_CLASS: &str = "text-sm text-muted-foreground";

/// The Terminals of the account in view, and what they offer.
#[component]
pub fn TerminalsPage() -> impl IntoView {
    let snapshot = use_storage_snapshot();
    let path = Signal::derive(|| format!("{ITEMS}?{}", SETTINGS.with(Settings::price_query)));
    let inventory = use_remote_data::<InventoryResponse>(
        use_scoped_path(path),
        Signal::derive(move || snapshot.read().revision),
    );
    use_restore_focus_on_recovery(inventory.status());
    let terminals = Memo::new(move |_| match &*inventory.data().read() {
        RemoteData::Ready(inventory) => {
            let items = inventory.items.iter();
            let terminals = items.filter(|item| item.terminal.is_some());
            terminals.cloned().collect()
        }
        _ => Vec::new(),
    });
    let any = Memo::new(move |_| !terminals.read().is_empty());
    let body = move || match inventory.status().get() {
        RemoteStatus::Loading => view! { <p class=NOTE_CLASS>{common::LOADING}</p> }.into_any(),
        RemoteStatus::Error => view! {
            <LoadError
                message=inventory.message()
                on_retry=inventory.retry()
                retrying=inventory.retrying()
            />
        }
        .into_any(),
        RemoteStatus::Ready if any.get() => {
            view! { <TerminalList terminals=terminals /> }.into_any()
        }
        RemoteStatus::Ready => view! { <p class=NOTE_CLASS>{copy::NO_TERMINALS}</p> }.into_any(),
    };
    view! {
        <PageHeader
            title=copy::PAGE_TITLE
            description=copy::PAGE_DESCRIPTION
            account=use_single_account_label()
        />
        <div class="min-h-0 flex-1 overflow-y-auto">{body}</div>
    }
}

use super::accounts::use_accounts;
use super::controls::FilterControls;
use super::filters::use_filters;
use super::selection::use_selection;
use crate::client::{
    Remote, RemoteStatus, use_remote_data, use_restore_focus_on_recovery, use_scoped_path,
    use_single_account_label, use_storage_snapshot,
};
use crate::components::export_items::ExportItems;
use crate::components::filtered_empty::FilteredEmpty;
use crate::components::item_collection::ItemCollection;
use crate::components::item_table::ItemTableSkeleton;
use crate::components::load_error::LoadError;
use crate::components::loading_region::LoadingRegion;
use crate::components::page_header::PageHeader;
use crate::components::reveal::Reveal;
use crate::components::transfer_bar::TransferBar;
use crate::router::{QUERY_KEY, use_router};
use crate::signals::row_memo;
use crate::stores::{SETTINGS, VIEW_MODE};
use leptos::prelude::*;
use oi_core::copy::items as copy;
use oi_core::items::items_page_config::CONTROLS_CLASS;
use oi_core::items::listed_inventory::{ListedInventory, keep_unchanged};
use oi_core::storage::config::storage_api::ITEMS;

const LOADING_CLASS: &str = "flex min-h-0 flex-1 flex-col";
const EMPTY_CLASS: &str = "text-muted-foreground";

/// What stands under the header.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Body {
    Loading,
    Failed,
    /// The filters let nothing through.
    NoMatches,
    NoItems,
    Items,
}

/// Every item of the account(s) in view.
#[component]
pub fn ItemsPage() -> impl IntoView {
    let router = use_router();
    let linked_query = Memo::new(move |_| {
        router
            .search()
            .with(|search| search.text(QUERY_KEY).unwrap_or_default().to_owned())
    });
    let accounts = use_accounts();
    let storage = use_storage_snapshot();
    let revision = Memo::new(move |_| storage.read().revision);
    let path = Memo::new(|_| SETTINGS.with(|s| format!("{ITEMS}?{}", s.price_query())));
    let data: Remote<ListedInventory> = use_remote_data(use_scoped_path(path), revision);
    use_restore_focus_on_recovery(data.status());

    let response = data.ready();
    let items = row_memo(move |before| {
        let response = response.get();
        response.map_or_else(Vec::new, |response| keep_unchanged(&response.items, before))
    });
    let currency = Memo::new(move |_| {
        let response = response.get();
        response.map_or_else(String::new, |response| response.currency.clone())
    });
    let filters = use_filters(items, accounts, linked_query);
    let rows = filters.rows;
    let selection = use_selection(rows, accounts);
    let status = data.status();
    let is_ready = Memo::new(move |_| status.get() == RemoteStatus::Ready);
    let body = Memo::new(move |_| match status.get() {
        RemoteStatus::Loading => Body::Loading,
        RemoteStatus::Error => Body::Failed,
        RemoteStatus::Ready if !rows.read().is_empty() => Body::Items,
        RemoteStatus::Ready if filters.active.get() => Body::NoMatches,
        RemoteStatus::Ready => Body::NoItems,
    });

    let export = move || {
        is_ready
            .get()
            .then(|| view! { <ExportItems items=rows currency=currency /> })
    };
    let content = move || match body.get() {
        Body::Loading | Body::Failed => ().into_any(),
        Body::NoMatches => {
            let title = move || {
                if filters.highlights_only.get() {
                    copy::NO_HIGHLIGHT_MATCHES
                } else {
                    copy::NO_MATCHES
                }
                .to_owned()
            };
            view! {
                <FilteredEmpty
                    title=Signal::derive(title)
                    body=copy::NO_MATCHES_BODY
                    action_label=copy::CLEAR_FILTERS
                    on_action=move |()| filters.clear()
                />
            }
            .into_any()
        }
        Body::NoItems => view! { <p class=EMPTY_CLASS>{copy::NO_ITEMS}</p> }.into_any(),
        Body::Items => {
            let names = accounts.all.get().then(|| Signal::from(accounts.names));
            view! {
                <ItemCollection
                    view=Signal::derive(|| VIEW_MODE.get())
                    items=rows
                    currency=currency
                    nostrip:account_names=names
                    selection=selection.selection
                />
            }
            .into_any()
        }
    };
    let waiting = move || match body.get() {
        Body::Loading => Some(
            view! {
                <LoadingRegion class=LOADING_CLASS>
                    <ItemTableSkeleton selectable=true show_account=accounts.all.get() />
                </LoadingRegion>
            }
            .into_any(),
        ),
        Body::Failed => Some(
            view! {
                <LoadError message=data.message() on_retry=data.retry() retrying=data.retrying() />
            }
            .into_any(),
        ),
        Body::NoMatches | Body::NoItems | Body::Items => None,
    };
    view! {
        <PageHeader
            title=copy::TITLE
            description=copy::DESCRIPTION
            account=use_single_account_label()
        >
            <div class=CONTROLS_CLASS>
                {export} <FilterControls filters=filters accounts=accounts />
            </div>
        </PageHeader>
        {waiting}
        <Reveal open=selection.any>
            <TransferBar
                selected=selection.held
                units=selection.units
                account_name=selection.account_name
                busy=selection.busy
                on_clear=move |()| selection.selection.on_change.run(Default::default())
            />
        </Reveal>
        {content}
    }
}

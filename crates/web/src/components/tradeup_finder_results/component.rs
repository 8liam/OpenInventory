use super::config::{COST, EMPTY_BODY, EMPTY_ICON, EMPTY_TITLE, EXPECTED_VALUE};
use super::contract::{ContractRows, contract_key, mentions};
use super::skeleton::FinderSkeleton;
use crate::client::{Remote, RemoteData, RemoteStatus};
use crate::components::empty_state::EmptyState;
use crate::components::item_search::ItemSearch;
use crate::components::load_error::LoadError;
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::items::tradeup_types::{TradeUpFinderResponse, TradeUpFinderResult};
use oi_core::tradeup::page_config::labels::{CONTRACT, NO_MATCHES, ROI};
use oi_core::utils::js_text::js_trim;
use std::collections::HashSet;
use std::sync::Arc;

/// What takes the place of the results.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shown {
    Loading,
    Error,
    Empty,
    Results,
}

/// The best-EV contracts the finder found in this account, or its loading and empty states.
#[component]
pub fn TradeUpFinderResults(
    finder: Remote<TradeUpFinderResponse>,
    #[prop(into)] on_open: Callback<Arc<TradeUpFinderResult>>,
) -> impl IntoView {
    let expanded = RwSignal::new(HashSet::<String>::new());
    let query = RwSignal::new(String::new());
    let data = finder.data();
    let currency = Memo::new(move |_| match &*data.read() {
        RemoteData::Ready(response) => response.currency.clone(),
        _ => String::new(),
    });
    let contracts = Memo::new(move |_| match &*data.read() {
        RemoteData::Ready(response) => response.results.iter().cloned().map(Arc::new).collect(),
        _ => Vec::new(),
    });
    let shown = Memo::new(move |_| match finder.status().get() {
        RemoteStatus::Loading => Shown::Loading,
        RemoteStatus::Error => Shown::Error,
        RemoteStatus::Ready if contracts.read().is_empty() => Shown::Empty,
        RemoteStatus::Ready => Shown::Results,
    });
    // The contracts the search leaves, each with its place in the list.
    let visible = Memo::new(move |_| {
        let query = js_trim(&query.read()).to_lowercase();
        let contracts = contracts.read();
        let matching = contracts
            .iter()
            .filter(|contract| mentions(contract, &query));
        matching.cloned().enumerate().collect::<Vec<_>>()
    });
    let toggle = move |key: &str| {
        expanded.update(|expanded| {
            if !expanded.remove(key) {
                expanded.insert(key.to_owned());
            }
        });
    };
    let row = move |ranked: Signal<(usize, Arc<TradeUpFinderResult>)>| {
        // The rows are keyed by it, so it never changes.
        let key = StoredValue::new(contract_key(&ranked.read_untracked().1));
        let open = Memo::new(move |_| key.with_value(|key| expanded.read().contains(key)));
        view! {
            <ContractRows
                ranked=ranked
                currency=currency
                open=open
                on_toggle=Callback::new(move |()| key.with_value(|key| toggle(key)))
                on_open=on_open
            />
        }
    };
    let no_matches = move || {
        let none = visible.read().is_empty();
        none.then(|| view! { <p class="p-4 text-muted-foreground">{NO_MATCHES}</p> })
    };
    let results = move || {
        let headings = [CONTRACT, EXPECTED_VALUE, COST, ROI]
            .map(|label| view! { <th class="h-9 px-2 sm:px-4 font-normal">{label}</th> });
        view! {
            <div>
                <ItemSearch value=query on_change=move |text| query.set(text) />
                <div class="overflow-x-auto rounded-lg border bg-card">
                    <table class="w-full table-fixed text-left text-sm">
                        <thead class="border-b text-xs text-muted-foreground">
                            <tr>{headings}</tr>
                        </thead>
                        <tbody>
                            {keyed(visible.into(), |_, (_, contract)| contract_key(contract), row)}
                        </tbody>
                    </table>
                    {no_matches}
                </div>
            </div>
        }
    };
    move || match shown.get() {
        Shown::Loading => view! { <FinderSkeleton /> }.into_any(),
        Shown::Error => view! {
            <LoadError
                message=finder.message()
                on_retry=finder.retry()
                retrying=finder.retrying()
            />
        }
        .into_any(),
        Shown::Empty => {
            view! { <EmptyState icon=EMPTY_ICON title=EMPTY_TITLE body=EMPTY_BODY /> }.into_any()
        }
        Shown::Results => results().into_any(),
    }
}

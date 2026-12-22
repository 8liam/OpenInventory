//! The trade-up page: a calculator for a contract of your own, and the finder of good ones.

mod calculator;

use crate::client::{
    PreviousPath, RemoteData, use_remote_data, use_remote_data_with, use_restore_focus_on_recovery,
    use_scoped_path, use_single_account_label, use_storage_snapshot,
};
use crate::components::page_header::PageHeader;
use crate::components::pill::Pill;
use crate::components::rarity_picker::{RarityOption, RarityPicker};
use crate::components::tradeup_finder_controls::TradeUpFinderControls;
use crate::components::tradeup_finder_results::TradeUpFinderResults;
use crate::router::{HistoryMode, Route, Search, VIEW_KEY, use_router};
use crate::stores::SETTINGS;
use calculator::{Calculator, CandidateList};
use leptos::prelude::*;
use oi_core::copy::tradeup as copy;
use oi_core::items::tradeup_types::{
    Refusable, TradeUpCandidatesResponse, TradeUpFinderResponse, TradeUpFinderResult,
    TradeUpOddsResponse,
};
use oi_core::settings::types::Settings;
use oi_core::storage::config::storage_api::{TRADE_UP, TRADE_UP_FINDER, TRADE_UP_ODDS};
use oi_core::tradeup::config::{DEFAULT_INPUT_RARITY, RARITIES, finder};
use oi_core::tradeup::page_config::TradeUpView;
use oi_core::tradeup::page_config::classes::SCROLL_REGION;
use std::collections::HashSet;
use std::sync::Arc;

/// Between item ids in the odds request.
const SELECTION_SEPARATOR: &str = ",";

/// The view a search names; anything unknown opens the trade-up itself.
pub fn view_from_search(search: &Search) -> TradeUpView {
    let named = search.text(VIEW_KEY).and_then(TradeUpView::parse);
    named.unwrap_or(TradeUpView::TradeUp)
}

fn rarity_options() -> Vec<RarityOption> {
    let option = |rarity: &oi_core::tradeup::config::WeaponRarity| RarityOption {
        id: rarity.id,
        label: copy::rarity_name(rarity.id).unwrap_or(rarity.id),
        color: rarity.color,
    };
    RARITIES.iter().map(option).collect()
}

#[component]
pub fn TradeUpPage() -> impl IntoView {
    let router = use_router();
    let view = Memo::new(move |_| view_from_search(&router.search().read()));
    let switch_view = move |to: TradeUpView| {
        // As TanStack Router, no second history entry for the address already open.
        if to != view.get_untracked() {
            let search = Search::default().with(VIEW_KEY, to.as_str());
            router.navigate(Route::TradeUp, search, HistoryMode::Push);
        }
    };
    let snapshot = use_storage_snapshot();
    let revision = Memo::new(move |_| snapshot.read().revision);
    let price_query = Memo::new(|_| SETTINGS.with(Settings::price_query));
    let rarity = RwSignal::new(DEFAULT_INPUT_RARITY);
    let selection = RwSignal::new(Vec::<String>::new());
    let stat_trak = RwSignal::new(finder::DEFAULT_STAT_TRAK_FILTER);
    let include_storage = RwSignal::new(false);

    let candidates_path =
        Signal::derive(move || format!("{TRADE_UP}?rarity={}&{}", rarity.get(), price_query.get()));
    let candidates =
        use_remote_data::<TradeUpCandidatesResponse>(use_scoped_path(candidates_path), revision);
    // Data fetched for the previous rarity lingers while the new one loads; ignore it.
    let ready = Memo::new_with_compare(
        move |_| match &*candidates.data().read() {
            RemoteData::Ready(response) => match &**response {
                Refusable::Ready(found) if found.rarity_id == rarity.get() => {
                    Some(Arc::new(CandidateList::new(found)))
                }
                _ => None,
            },
            _ => None,
        },
        |_, _| true,
    );
    // Drop picks that are no longer available (moved, locked, or the rarity changed).
    let picks = Memo::new(move |_| {
        let ready = ready.read();
        let Some(ready) = ready.as_ref() else {
            return Vec::new();
        };
        let available: HashSet<&str> = ready.items.iter().map(|item| item.id.as_str()).collect();
        let mut seen = HashSet::new();
        let selection = selection.read();
        let picks = selection
            .iter()
            .filter(|id| available.contains(id.as_str()) && seen.insert(id.as_str()));
        picks.cloned().collect::<Vec<_>>()
    });
    let odds_path = use_scoped_path(Signal::derive(move || {
        let ids = picks.read().join(SELECTION_SEPARATOR);
        let (rarity, prices) = (rarity.get(), price_query.get());
        format!("{TRADE_UP_ODDS}?rarity={rarity}&ids={ids}&{prices}")
    }));
    let odds_path = Signal::derive(move || {
        let any = !picks.read().is_empty();
        odds_path.get().filter(|_| any)
    });
    let odds = use_remote_data::<TradeUpOddsResponse>(odds_path, revision);
    let finder_path = use_scoped_path(Signal::derive(move || {
        let (rarity, prices) = (rarity.get(), price_query.get());
        let (stat_trak, storage) = (stat_trak.get(), include_storage.get());
        format!(
            "{TRADE_UP_FINDER}?rarity={rarity}&statTrak={stat_trak}&includeStorage={storage}&{prices}"
        )
    }));
    // Contracts found under other filters must not stay open-able while new ones load.
    let finder =
        use_remote_data_with::<TradeUpFinderResponse>(finder_path, revision, PreviousPath::Discard);
    use_restore_focus_on_recovery(candidates.status());
    use_restore_focus_on_recovery(odds.status());
    use_restore_focus_on_recovery(finder.status());

    let choose_rarity = move |id: &'static str| {
        rarity.set(id);
        selection.set(Vec::new());
    };
    let open_contract = move |contract: Arc<TradeUpFinderResult>| {
        selection.set(contract.input_ids.clone());
        switch_view(TradeUpView::TradeUp);
    };
    let pill = |to: TradeUpView| {
        view! {
            <Pill
                active=Signal::derive(move || view.get() == to)
                on_click=move |()| switch_view(to)
            >
                {to.label()}
            </Pill>
        }
    };
    view! {
        <PageHeader
            title=copy::TITLE
            description=copy::DESCRIPTION
            account=use_single_account_label()
        >
            <RarityPicker
                label=copy::RARITY
                options=rarity_options()
                value=rarity
                on_change=choose_rarity
            />
        </PageHeader>
        <div role="group" aria-label=copy::TITLE class="mb-4 flex flex-wrap gap-1.5">
            {TradeUpView::ALL.iter().copied().map(pill).collect_view()}
        </div>
        // One scroll region for the whole page, so the calculator never gets squeezed below the
        // finder.
        <div role="region" aria-label=copy::TITLE tabindex="0" class=SCROLL_REGION>
            <div hidden=move || view.get() != TradeUpView::Finder class="space-y-4">
                <TradeUpFinderControls
                    stat_trak=stat_trak
                    on_stat_trak_change=move |filter| stat_trak.set(filter)
                    include_storage=include_storage
                    on_include_storage_change=move |include| include_storage.set(include)
                />
                <TradeUpFinderResults finder=finder on_open=open_contract />
            </div>
            <div hidden=move || view.get() != TradeUpView::TradeUp class="space-y-4">
                <Calculator
                    candidates=candidates
                    ready=ready
                    picks=picks
                    selection=selection
                    odds=odds
                />
            </div>
        </div>
    }
}

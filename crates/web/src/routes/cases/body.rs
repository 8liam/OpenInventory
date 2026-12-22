use crate::components::bar_list::BarList;
use crate::components::case_rarity_insights::CaseRarityInsights;
use crate::components::case_summary::CaseSummary;
use crate::components::cases_skeleton::CasesBodySkeleton;
use crate::components::donut_chart::DonutChart;
use crate::components::loading_region::LoadingRegion;
use crate::components::monthly_bars::MonthlyBars;
use crate::components::opening_list::OpeningList;
use crate::components::panel::Panel;
use crate::components::pulled_list::PulledList;
use crate::dom::{data_color, number};
use crate::view::while_some;
use leptos::prelude::*;
use oi_core::cases::config::{UNKNOWN_RARITY_COLOR, classes};
use oi_core::cases::rarity_slices::build_rarity_slices;
use oi_core::cases::types::{CaseStats, CasesResponse, OpeningKind};
use oi_core::cn;
use oi_core::copy::cases::{
    EMPTY, EMPTY_OTHER, RAREST_TITLE, RARITY_TITLE, TOP_ITEMS_TITLE, UNKNOWN_RARITY, kind_copy,
    per_month,
};
use oi_core::items::dashboard_types::Slice;
use std::sync::Arc;

/// What there is to show of the kind the user picked.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Content {
    /// The response on screen is another kind's.
    Pending,
    Nothing,
    Stats,
}

const fn empty_text(kind: OpeningKind) -> &'static str {
    match kind {
        OpeningKind::Case => EMPTY,
        OpeningKind::Souvenir | OpeningKind::Capsule | OpeningKind::TradeUp | OpeningKind::Drop => {
            EMPTY_OTHER
        }
    }
}

/// CS2's rarity colours, darkened on the light card only where they would miss 3:1.
fn rarity_slices(stats: &CaseStats) -> Vec<Slice> {
    let slices = build_rarity_slices(
        &stats.rarity,
        stats.total,
        UNKNOWN_RARITY,
        UNKNOWN_RARITY_COLOR,
    );
    let slices = slices.into_iter().map(|slice| Slice {
        label: slice.label,
        value: slice.value.into(),
        count: slice.count,
        color: Some(data_color(&slice.color)),
    });
    slices.collect()
}

/// Everything under the pills: the picked kind's figures, a skeleton until they are there, or a
/// line that says there are none.
#[component]
pub fn CasesBody(
    response: Signal<Arc<CasesResponse>>,
    #[prop(into)] kind: Signal<OpeningKind>,
    #[prop(into)] running: Signal<bool>,
) -> impl IntoView {
    // A refetch keeps the previous response on screen; never show another kind's numbers under
    // this pill.
    let content = Memo::new(move |_| {
        let stats = &response.read().stats;
        if stats.kind != kind.get() {
            Content::Pending
        } else if stats.total == 0 {
            Content::Nothing
        } else {
            Content::Stats
        }
    });
    let stats = Memo::new(move |_| {
        (content.get() == Content::Stats).then(|| response.read().stats.clone())
    });
    let nothing = move || {
        (!running.get()).then(|| view! { <p class=classes::MUTED>{empty_text(kind.get())}</p> })
    };
    let placeholder = move || match content.get() {
        Content::Pending => Some(
            view! {
                <LoadingRegion class=classes::CONTENTS>
                    <CasesBodySkeleton />
                </LoadingRegion>
            }
            .into_any(),
        ),
        Content::Nothing => Some(nothing.into_any()),
        Content::Stats => None,
    };
    view! {
        {placeholder}
        {while_some(stats, |stats| view! { <KindStats stats=stats /> })}
    }
}

#[component]
fn KindStats(stats: Signal<CaseStats>) -> impl IntoView {
    let kind = Memo::new(move |_| stats.read().kind);
    let is_case = Memo::new(move |_| kind.get() == OpeningKind::Case);
    let slices = Memo::new(move |_| rarity_slices(&stats.read()));
    let months = Memo::new(move |_| stats.read().per_month.clone());
    let rarest = Memo::new(move |_| stats.read().rarest.clone());
    let recent = Memo::new(move |_| stats.read().recent.clone());
    let top_items = Memo::new(move |_| stats.read().top_items.clone());
    let top_cases = Memo::new(move |_| stats.read().top_cases.clone());
    let has_sources = Memo::new(move |_| !top_cases.read().is_empty());

    let empty = Signal::derive(move || empty_text(kind.get()).to_owned());
    let lists_class = move || {
        let columns = if has_sources.get() {
            classes::LIST_GRID_THREE
        } else {
            classes::LIST_GRID_TWO
        };
        cn!(classes::LIST_GRID, columns)
    };
    let insights = move || {
        is_case
            .get()
            .then(|| view! { <CaseRarityInsights stats=stats /> })
    };
    let sources = move || {
        has_sources.get().then(|| {
            view! {
                <Panel title=Signal::derive(move || kind_copy(kind.get()).sources.to_owned())>
                    <PulledList items=top_cases />
                </Panel>
            }
        })
    };
    view! {
        <CaseSummary stats=stats />
        {insights}
        <div class=classes::SUMMARY_GRID>
            <Panel title=RARITY_TITLE class=classes::RARITY_PANEL>
                <DonutChart
                    slices=slices
                    currency=""
                    total_label=Signal::derive(move || kind_copy(kind.get()).headline.to_owned())
                    format_value=number
                />
                <div class=classes::RARITY_BARS>
                    <BarList slices=slices currency="" show_value=false />
                </div>
            </Panel>
            <div class=classes::SIDE_COLUMN>
                <Panel title=Signal::derive(move || per_month(kind_copy(kind.get())))>
                    <MonthlyBars months=months />
                </Panel>
                <Panel title=RAREST_TITLE>
                    <OpeningList openings=rarest empty_text=empty />
                </Panel>
            </div>
        </div>
        <div class=lists_class>
            <Panel title=TOP_ITEMS_TITLE>
                <PulledList items=top_items />
            </Panel>
            {sources}
            <Panel title=Signal::derive(move || kind_copy(kind.get()).recent.to_owned())>
                <OpeningList openings=recent empty_text=empty />
            </Panel>
        </div>
    }
}

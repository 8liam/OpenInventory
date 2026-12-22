use super::config::{
    BANNER_CLASS, LIST_CLASS, ROOT_CLASS, ROW_CLASS, ROW_ITEM_CLASS, ROW_SIDE_CLASS, TIER_ROWS,
};
use crate::components::bar_list::BarListSkeleton;
use crate::components::case_summary::CaseSummarySkeleton;
use crate::components::donut_chart::DonutChartSkeleton;
use crate::components::kind_pills::KindPills;
use crate::components::loading_region::LoadingRegion;
use crate::components::panel::Panel;
use crate::components::skeleton::Skeleton;
use crate::components::{monthly_bars, opening_list, pulled_list};
use crate::dom::px;
use leptos::prelude::*;
use oi_core::cases::config::DEFAULT_OPENING_KIND;
use oi_core::cases::config::skeleton::{
    RAREST_ROWS, RARITY_ROWS, RECENT_ROWS, SOURCE_ROWS, TOP_ROWS,
};
use oi_core::copy::cases::{
    ODDS_TITLE, RAREST_TITLE, RARITY_TITLE, STREAKS_TITLE, TOP_ITEMS_TITLE, kind_copy, per_month,
};

/// What stands on the right of a placeholder row.
#[derive(Clone, Copy)]
enum Side {
    /// A count.
    Count,
    /// Where the item came from, and when.
    Origin,
}

fn item_row(thumb: u32, side: Side) -> impl IntoView {
    let side_px = px(thumb.into());
    let side = match side {
        Side::Origin => view! {
            <div class=ROW_SIDE_CLASS>
                <Skeleton class="h-3.5 w-24" />
                <Skeleton class="h-3.5 w-16" />
            </div>
        }
        .into_any(),
        Side::Count => view! { <Skeleton class="h-lh w-6 shrink-0" /> }.into_any(),
    };
    view! {
        <li class=ROW_CLASS>
            <div class=ROW_ITEM_CLASS>
                <Skeleton
                    class="shrink-0 rounded-md"
                    style=format!("width: {side_px}; height: {side_px}")
                />
                <div class="min-w-0">
                    <Skeleton class="mb-0.5 h-[11px] w-16" />
                    <Skeleton class="h-4 w-36" />
                </div>
            </div>
            {side}
        </li>
    }
}

fn item_rows(rows: usize, thumb: u32, side: Side) -> impl IntoView {
    let rows = (0..rows).map(|_| item_row(thumb, side)).collect_view();
    view! { <ul class=LIST_CLASS>{rows}</ul> }
}

/// Streaks and odds: a figure per tier, and two bars per tier.
fn tier_panels() -> impl IntoView {
    let streak = |_| {
        view! {
            <div class="space-y-1.5">
                <Skeleton class="h-3 w-20" />
                <Skeleton class="h-6 w-10" />
            </div>
        }
    };
    let odds = |_| {
        view! {
            <div class="space-y-2">
                <Skeleton class="h-3 w-28" />
                <Skeleton class="h-2.5 w-full rounded-full" />
                <Skeleton class="h-2.5 w-4/5 rounded-full" />
            </div>
        }
    };
    view! {
        <div class="grid grid-cols-1 gap-4 xl:grid-cols-5">
            <Panel title=STREAKS_TITLE class="xl:col-span-2">
                <div class="grid grid-cols-2 gap-4 sm:grid-cols-5 xl:grid-cols-1">
                    {(0..TIER_ROWS).map(streak).collect_view()}
                </div>
            </Panel>
            <Panel title=ODDS_TITLE class="xl:col-span-3">
                <div class="space-y-5">{(0..TIER_ROWS).map(odds).collect_view()}</div>
            </Panel>
        </div>
    }
}

/// Everything under the pills: summary, rarity, monthly chart, rarest pulls and the lists.
#[component]
pub fn CasesBodySkeleton() -> impl IntoView {
    let kind = kind_copy(DEFAULT_OPENING_KIND);
    let opening = opening_list::THUMB_SIZE;
    let pulled = pulled_list::THUMB_SIZE;
    view! {
        <CaseSummarySkeleton />
        {tier_panels()}
        <div class="grid grid-cols-1 gap-4 lg:grid-cols-5">
            <Panel title=RARITY_TITLE class="lg:col-span-2">
                <DonutChartSkeleton />
                <div class="mt-5">
                    <BarListSkeleton rows=RARITY_ROWS />
                </div>
            </Panel>
            <div class="flex flex-col gap-4 lg:col-span-3">
                <Panel title=per_month(kind)>
                    <Skeleton
                        class="w-full rounded-md"
                        style=format!("height: {}", px(monthly_bars::HEIGHT))
                    />
                    <Skeleton class="mt-1.5 h-lh w-full text-[11px]" />
                </Panel>
                <Panel title=RAREST_TITLE>{item_rows(RAREST_ROWS, opening, Side::Origin)}</Panel>
            </div>
        </div>
        <div class="grid grid-cols-1 gap-4 lg:grid-cols-3">
            <Panel title=TOP_ITEMS_TITLE>{item_rows(TOP_ROWS, pulled, Side::Count)}</Panel>
            <Panel title=kind.sources>{item_rows(SOURCE_ROWS, pulled, Side::Count)}</Panel>
            <Panel title=kind.recent>{item_rows(RECENT_ROWS, opening, Side::Origin)}</Panel>
        </div>
    }
}

/// The cases page before its first response: banner, pills and body.
#[component]
pub fn CasesSkeleton() -> impl IntoView {
    view! {
        <LoadingRegion class=ROOT_CLASS>
            <div class=BANNER_CLASS>
                <Skeleton class="h-4 w-56" />
                <Skeleton class="h-7 w-28 rounded-md" />
            </div>
            <KindPills selected=DEFAULT_OPENING_KIND on_select=|_| () />
            <CasesBodySkeleton />
        </LoadingRegion>
    }
}

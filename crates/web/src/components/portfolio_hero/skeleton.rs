use super::config::{
    CHANGE_CLASS, CHART_CLASS, INTRO_CLASS, ROOT_CLASS, STAT_CLASS, STATS_CLASS, TOP_CLASS,
};
use crate::components::history_panel::{
    HISTORY_PILLS_CLASS, HISTORY_TOOLBAR_CLASS, HistoryRange, HistorySeries,
};
use crate::components::skeleton::Skeleton;
use crate::components::value_chart;
use crate::dom::px;
use leptos::prelude::*;

/// Inventory, storage and items; charms are not always there.
const STAT_ROWS: usize = 3;

/// Same box as `PortfolioHero`: kicker and figure, the stat list, filter pills and the chart.
#[component]
pub fn PortfolioHeroSkeleton() -> impl IntoView {
    let stat = |_| {
        view! {
            <div class=STAT_CLASS>
                <Skeleton class="h-4 w-16" />
                <Skeleton class="h-4 w-28" />
            </div>
        }
    };
    let series = HistorySeries::ALL.map(|_| view! { <Skeleton class="h-7 w-20 rounded-md" /> });
    let ranges = HistoryRange::ALL.map(|_| view! { <Skeleton class="h-7 w-11 rounded-md" /> });
    view! {
        <section class=ROOT_CLASS>
            <div class=TOP_CLASS>
                <div class=INTRO_CLASS>
                    <Skeleton class="h-3.5 w-20" />
                    <Skeleton class="mt-4 h-12 w-56 @md:h-16 @md:w-72 @3xl:h-20 @3xl:w-96" />
                    <div class=CHANGE_CLASS></div>
                </div>
                <div class=STATS_CLASS>{(0..STAT_ROWS).map(stat).collect_view()}</div>
            </div>
            <div class=CHART_CLASS>
                <div class="px-0 pb-3 pt-4">
                    <div class=HISTORY_TOOLBAR_CLASS>
                        <div class=HISTORY_PILLS_CLASS>{series.collect_view()}</div>
                        <div class=HISTORY_PILLS_CLASS>{ranges.collect_view()}</div>
                    </div>
                    <Skeleton
                        class="w-full rounded-md"
                        style=format!("height: {}", px(value_chart::HEIGHT))
                    />
                </div>
            </div>
        </section>
    }
}

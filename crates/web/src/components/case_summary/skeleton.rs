use super::config::{ROOT_CLASS, STAT_CLASS, STATS_CLASS, TOP_CLASS};
use crate::components::skeleton::Skeleton;
use leptos::prelude::*;

/// The first kind shown is cases, which have this many stats.
const STAT_ROWS: usize = 3;

/// Same box as `CaseSummary`: kicker, figure and the stat list.
#[component]
pub fn CaseSummarySkeleton() -> impl IntoView {
    let stat = |_| {
        view! {
            <div class=STAT_CLASS>
                <Skeleton class="h-4 w-20" />
                <Skeleton class="h-4 w-12" />
            </div>
        }
    };
    view! {
        <section class=ROOT_CLASS>
            <div class=TOP_CLASS>
                <div>
                    <Skeleton class="h-3.5 w-24" />
                    <Skeleton class="mt-3 h-12 w-32 @md:h-16" />
                </div>
                <div class=STATS_CLASS>{(0..STAT_ROWS).map(stat).collect_view()}</div>
            </div>
        </section>
    }
}

use super::config::{
    BARS_CLASS, BreakdownKey, DEFAULT_TAB, HEADER_CLASS, ROW_LIMIT, SECTION_CLASS,
    TAB_ACTIVE_CLASS, TAB_CLASS, TABLIST_CLASS, TITLE_CLASS,
};
use crate::components::bar_list::BarListSkeleton;
use crate::components::donut_chart::DonutChartSkeleton;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::copy::dashboard::BREAKDOWN_TITLE;

/// The real title and tabs (they need no data), with a ring and rows where the numbers go.
#[component]
pub fn BreakdownPanelSkeleton(#[prop(optional, into)] class: Signal<String>) -> impl IntoView {
    let tab = |key: BreakdownKey| {
        let class = cn!(TAB_CLASS, (key == DEFAULT_TAB).then_some(TAB_ACTIVE_CLASS));
        view! { <span class=class>{key.label()}</span> }
    };
    view! {
        <section class=move || cn!(SECTION_CLASS, class.get())>
            <header class=HEADER_CLASS>
                <h2 class=TITLE_CLASS>{BREAKDOWN_TITLE}</h2>
                <div class=TABLIST_CLASS>{BreakdownKey::ALL.map(tab).collect_view()}</div>
            </header>
            <DonutChartSkeleton />
            <div class=BARS_CLASS>
                // The tail folds into one "Other" row, hence one more than the row limit.
                <BarListSkeleton rows=ROW_LIMIT + 1 />
            </div>
        </section>
    }
}

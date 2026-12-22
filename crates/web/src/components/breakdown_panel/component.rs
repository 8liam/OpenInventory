use super::config::{
    BARS_CLASS, BreakdownKey, DEFAULT_TAB, HEADER_CLASS, ROW_LIMIT, SECTION_CLASS,
    TAB_ACTIVE_CLASS, TAB_CLASS, TABLIST_CLASS, TITLE_CLASS,
};
use super::slices::color_slices;
use crate::components::bar_list::BarList;
use crate::components::donut_chart::DonutChart;
use crate::dom::aria;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::copy::dashboard::{BREAKDOWN_TITLE, OTHER_LABEL, TOTAL_VALUE};
use oi_core::items::dashboard_types::Dashboard;
use std::sync::Arc;

/// The level of the panel's heading, for where it sits in the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HeadingLevel {
    #[default]
    Two,
    Four,
}

/// One panel, one question at a time: where the value sits by type, rarity, wear or location.
#[component]
pub fn BreakdownPanel(
    #[prop(into)] dashboard: Signal<Arc<Dashboard>>,
    #[prop(into)] currency: Signal<String>,
    #[prop(optional, into)] class: Signal<String>,
    #[prop(optional)] heading_level: HeadingLevel,
) -> impl IntoView {
    let selected = RwSignal::new(DEFAULT_TAB);
    let highlight = RwSignal::new(None::<String>);
    let slices = Memo::new(move |_| {
        let key = selected.get();
        color_slices(&key.slices(&dashboard.read()), OTHER_LABEL, key.scheme())
    });
    let tab = move |key: BreakdownKey| {
        let active = move || selected.get() == key;
        let select = move |_| {
            selected.set(key);
            highlight.set(None);
        };
        view! {
            <button
                role="tab"
                type="button"
                aria-selected=move || aria(active())
                on:click=select
                class=move || cn!(TAB_CLASS, active().then_some(TAB_ACTIVE_CLASS))
            >
                {key.label()}
            </button>
        }
    };
    let heading = match heading_level {
        HeadingLevel::Two => view! { <h2 class=TITLE_CLASS>{BREAKDOWN_TITLE}</h2> }.into_any(),
        HeadingLevel::Four => view! { <h4 class=TITLE_CLASS>{BREAKDOWN_TITLE}</h4> }.into_any(),
    };
    view! {
        <section class=move || cn!(SECTION_CLASS, class.get())>
            <header class=HEADER_CLASS>
                {heading}
                <div role="tablist" class=TABLIST_CLASS>
                    {BreakdownKey::ALL.map(tab).collect_view()}
                </div>
            </header>
            <DonutChart
                slices=slices
                currency=currency
                total_label=TOTAL_VALUE
                active_label=highlight
                on_active_change=move |label| highlight.set(label)
            />
            <div class=BARS_CLASS>
                <BarList
                    slices=slices
                    currency=currency
                    // The slices are already folded, so all of them fit: the limit plus "Other".
                    limit=ROW_LIMIT + 1
                    active_label=highlight
                    on_active_change=move |label| highlight.set(label)
                />
            </div>
        </section>
    }
}

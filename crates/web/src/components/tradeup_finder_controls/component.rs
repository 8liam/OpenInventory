use super::config::{INCLUDE_STORAGE, SELECT_WIDTH, STAT_TRAK_LABEL, TITLE, stat_trak_text};
use crate::components::select::{Select, SelectOption};
use crate::dom::{controlled_checkbox, use_id};
use leptos::prelude::*;
use oi_core::items::tradeup_types::TradeUpStatTrakFilter;

/// Filters for the best-EV contract search: StatTrak mix and whether storage units count.
#[component]
pub fn TradeUpFinderControls(
    #[prop(into)] stat_trak: Signal<TradeUpStatTrakFilter>,
    #[prop(into)] on_stat_trak_change: Callback<TradeUpStatTrakFilter>,
    #[prop(into)] include_storage: Signal<bool>,
    #[prop(into)] on_include_storage_change: Callback<bool>,
) -> impl IntoView {
    let heading_id = use_id();
    let options: Vec<SelectOption> = TradeUpStatTrakFilter::ALL
        .iter()
        .map(|&filter| SelectOption {
            id: filter.as_str().to_owned(),
            label: stat_trak_text(filter).to_owned(),
            ..SelectOption::default()
        })
        .collect();
    let choose = move |id: String| {
        if let Some(filter) = TradeUpStatTrakFilter::parse(&id) {
            on_stat_trak_change.run(filter);
        }
    };
    view! {
        <section
            aria-labelledby=heading_id
            class="flex shrink-0 flex-wrap items-center gap-x-4 gap-y-2 rounded-lg border bg-card p-3"
        >
            <h2 id=heading_id class="mr-auto font-medium">
                {TITLE}
            </h2>
            <div class="flex items-center gap-2 text-muted-foreground">
                <span aria-hidden="true">{STAT_TRAK_LABEL}</span>
                <Select
                    value=Signal::derive(move || stat_trak.get().as_str().to_owned())
                    aria_label=STAT_TRAK_LABEL
                    class=SELECT_WIDTH
                    options=options
                    on_change=choose
                />
            </div>
            <label class="flex items-center gap-2">
                <input
                    type="checkbox"
                    checked=include_storage.get_untracked()
                    prop:checked=include_storage
                    on:change=controlled_checkbox(include_storage, on_include_storage_change)
                    class="size-4 accent-accent-ink"
                />
                {INCLUDE_STORAGE}
            </label>
        </section>
    }
}

use super::candidates::Candidates;
use super::config::panel_title;
use super::slots::InputSlots;
use crate::components::button::{Button, ButtonVariant};
use crate::components::item_search::ItemSearch;
use crate::components::panel::Panel;
use crate::view::Slot;
use leptos::prelude::*;
use oi_core::copy::tradeup as copy;
use oi_core::items::listed_item::ListedItem;
use std::collections::HashSet;
use std::sync::Arc;

/// Input slots on top, a funnel down to the outcome, then every skin you can add, cheapest first.
#[component]
pub fn TradeUpInputs(
    #[prop(into)] candidates: Signal<Vec<Arc<ListedItem>>>,
    #[prop(into)] selected_ids: Signal<Arc<HashSet<String>>>,
    #[prop(into)] input_count: Signal<u32>,
    #[prop(into)] currency: Signal<String>,
    #[prop(into)] on_toggle: Callback<String>,
    #[prop(into)] on_auto_fill: Callback<()>,
    #[prop(into)] on_clear: Callback<()>,
) -> impl IntoView {
    let query = RwSignal::new(String::new());
    let input_count = Memo::new(move |_| input_count.get() as usize);
    let selected = Memo::new(move |_| {
        let (candidates, ids) = (candidates.read(), selected_ids.read());
        let selected = candidates.iter().filter(|item| ids.contains(&item.id));
        selected.cloned().collect::<Vec<_>>()
    });
    let full = Memo::new(move |_| selected.read().len() >= input_count.get());
    let stat_trak = Memo::new(move |_| selected.read().first().map(|item| item.is_stat_trak));
    let no_candidates = Memo::new(move |_| candidates.read().is_empty());
    let none_selected = Memo::new(move |_| selected.read().is_empty());
    let actions = Slot::new(move || {
        view! {
            <div class="flex gap-2">
                <Button small=true on:click=move |_| on_auto_fill.run(()) disabled=no_candidates>
                    {copy::AUTO_FILL}
                </Button>
                <Button
                    small=true
                    variant=ButtonVariant::Ghost
                    on:click=move |_| on_clear.run(())
                    disabled=none_selected
                >
                    {copy::CLEAR}
                </Button>
            </div>
        }
    });
    let list = move || {
        if no_candidates.get() {
            view! { <p class="text-muted-foreground">{copy::NO_CANDIDATES}</p> }.into_any()
        } else {
            view! {
                <Candidates
                    candidates=candidates
                    query=query
                    selected_ids=selected_ids
                    full=full
                    stat_trak=stat_trak
                    currency=currency
                    on_toggle=on_toggle
                />
            }
            .into_any()
        }
    };
    let title = move || panel_title(copy::INPUTS, selected.read().len(), input_count.get());
    view! {
        <Panel title=Signal::derive(title) action=actions>
            <InputSlots selected=selected input_count=input_count on_remove=on_toggle />
            <ItemSearch value=query on_change=move |text| query.set(text) />
            {list}
        </Panel>
    }
}

use super::config::{
    FUNNEL_CLASS, FUNNEL_LINE_CLASS, FUNNEL_LINE_ON_CLASS, SLOT_CLASS, SLOT_EMPTY_CLASS,
    SLOT_FILLED_CLASS, SLOT_FLOAT_CLASS, SLOT_NAME_CLASS, SLOT_NUMBER_CLASS, SLOT_RARITY_CLASS,
    SLOT_THUMB_CLASS, SLOT_THUMB_SIZE, SLOTS_CLASS, VISUAL_CLASS, funnel, slot_label, slot_number,
    visual_style,
};
use crate::components::item_thumb::ItemThumb;
use crate::dom::number;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::copy::common::EMPTY;
use oi_core::copy::tradeup::REMOVE;
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::format::format_float;
use std::sync::Arc;

/// One slot per input, filled ones first, and the funnel that leads from them to the outcomes.
#[component]
pub fn InputSlots(
    /// What fills the slots, in the order of the candidates.
    #[prop(into)]
    selected: Signal<Vec<Arc<ListedItem>>>,
    input_count: Memo<usize>,
    /// Called with the id of the item to take out.
    on_remove: Callback<String>,
) -> impl IntoView {
    let slots = move || {
        let slot =
            |index| view! { <InputSlot index=index selected=selected on_remove=on_remove /> };
        (0..input_count.get()).map(slot).collect_view()
    };
    let lines = move || {
        let count = input_count.get();
        let line = |slot| {
            let class = move || {
                if slot < selected.read().len() {
                    FUNNEL_LINE_ON_CLASS
                } else {
                    FUNNEL_LINE_CLASS
                }
            };
            view! {
                <path
                    d=funnel_line(slot, count)
                    fill="none"
                    vector-effect="non-scaling-stroke"
                    class=class
                />
            }
        };
        (0..count).map(line).collect_view()
    };
    view! {
        <div class=VISUAL_CLASS style=move || visual_style(input_count.get())>
            <ul class=SLOTS_CLASS>{slots}</ul>
            <svg
                aria-hidden="true"
                class=FUNNEL_CLASS
                viewBox=format!("0 0 {} {}", funnel::WIDTH, funnel::HEIGHT)
                preserveAspectRatio="none"
            >
                {lines}
            </svg>
        </div>
    }
}

/// The curve from the foot of a slot to its place at the apex.
fn funnel_line(slot: usize, count: usize) -> String {
    let middle = (slot as f64 + 0.5) / count as f64;
    let x = number(middle * funnel::WIDTH);
    let apex = number(funnel::WIDTH / 2.0 + (middle - 0.5) * 2.0 * funnel::APEX_HALF_WIDTH);
    let (bend, foot) = (number(funnel::HEIGHT / 2.0), number(funnel::HEIGHT));
    format!("M{x} 0 C{x} {bend} {apex} {bend} {apex} {foot}")
}

#[component]
fn InputSlot(
    index: usize,
    selected: Signal<Vec<Arc<ListedItem>>>,
    on_remove: Callback<String>,
) -> impl IntoView {
    let item = Memo::new(move |_| selected.read().get(index).cloned());
    // The button is the same element whichever item fills the slot, so taking several out by
    // keyboard needs no refocusing.
    let filled = Memo::new(move |_| item.read().is_some());
    let number = move || {
        view! {
            <span aria-hidden="true" class=SLOT_NUMBER_CLASS>
                {slot_number(index)}
            </span>
        }
    };
    let content = move || {
        if filled.get() {
            view! { <FilledSlot item=item on_remove=on_remove>{number()}</FilledSlot> }.into_any()
        } else {
            view! { <span class=cn!(SLOT_CLASS, SLOT_EMPTY_CLASS)>{number()}</span> }.into_any()
        }
    };
    view! { <li>{content}</li> }
}

#[component]
fn FilledSlot(
    item: Memo<Option<Arc<ListedItem>>>,
    on_remove: Callback<String>,
    children: Children,
) -> impl IntoView {
    let label = Memo::new(move |_| {
        let item = item.read();
        let item = item.as_ref();
        item.map(|item| slot_label(&item.name, item.rarity_name.as_deref(), REMOVE))
    });
    let color = Memo::new(move |_| {
        let item = item.read();
        let color = item.as_ref()?.rarity_color.clone();
        color.filter(|color| !color.is_empty())
    });
    let rarity = move || {
        color.get().map(|color| {
            let style = format!("background: {color}");
            view! { <span aria-hidden="true" class=SLOT_RARITY_CLASS style=style></span> }
        })
    };
    let float = move || {
        let wear = item.read().as_ref()?.wear;
        Some(wear.map_or_else(|| EMPTY.to_owned(), format_float))
    };
    let remove = move |_| {
        if let Some(item) = item.get_untracked() {
            on_remove.run(item.id.clone());
        }
    };
    view! {
        <button
            class=cn!(SLOT_CLASS, SLOT_FILLED_CLASS)
            type="button"
            title=move || label.get()
            aria-label=move || label.get()
            on:click=remove
        >
            {children()}
            {rarity}
            <ItemThumb
                image_url=Signal::derive(move || item.read().as_ref()?.image_url.clone())
                rarity_color=color
                show_rarity_bar=false
                size=SLOT_THUMB_SIZE
                class=SLOT_THUMB_CLASS
            />
            <span class=SLOT_FLOAT_CLASS>{float}</span>
            <span class=SLOT_NAME_CLASS>
                {move || item.read().as_ref().map(|item| item.name.clone())}
            </span>
        </button>
    }
}

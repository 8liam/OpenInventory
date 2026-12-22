use super::config::{
    DETAIL_CLASS, INSPECT_CLASS, LABEL_CLASS, LABEL_DISABLED_CLASS, LOCATION_CLASS, PRICE_CLASS,
    ROW_CLASS, ROW_SELECTED_CLASS,
};
use crate::components::item_cell::ItemCell;
use crate::components::item_inspect::ItemInspectButton;
use crate::dom::controlled_checkbox;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::copy::common::EMPTY;
use oi_core::copy::item_columns::FLOAT;
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::format::{format_float, format_money};
use std::sync::Arc;

/// A skin that can go into the trade-up: a checkbox with everything needed to choose it.
#[component]
pub fn Candidate(
    #[prop(into)] item: Signal<Arc<ListedItem>>,
    #[prop(into)] currency: Signal<String>,
    #[prop(into)] selected: Signal<bool>,
    /// The trade-up is full, or takes the other kind of StatTrak.
    #[prop(into)]
    disabled: Signal<bool>,
    on_toggle: Callback<()>,
) -> impl IntoView {
    let row_class = move || cn!(ROW_CLASS, selected.get().then_some(ROW_SELECTED_CLASS));
    let label_class = move || cn!(LABEL_CLASS, disabled.get().then_some(LABEL_DISABLED_CLASS));
    let float = move || {
        let wear = item.read().wear;
        wear.map_or_else(|| EMPTY.to_owned(), format_float)
    };
    let price = move || match item.read().price {
        Some(price) => format_money(price, &currency.read()),
        None => EMPTY.to_owned(),
    };
    view! {
        <li class=row_class>
            <label class=label_class>
                <input
                    type="checkbox"
                    class="row-span-2 lg:row-span-1"
                    checked=selected.get_untracked()
                    prop:checked=selected
                    disabled=disabled
                    on:change=controlled_checkbox(
                        selected,
                        Callback::new(move |_| on_toggle.run(())),
                    )
                />
                <div class="min-w-0">
                    {move || view! { <ItemCell item=item.get() currency=currency.get() /> }}
                </div>
                <div class=DETAIL_CLASS>
                    <span class="tabular shrink-0 lg:text-right">
                        <span class="lg:hidden">{format!("{FLOAT}: ")}</span>
                        {float}
                    </span>
                    <span class=LOCATION_CLASS>{move || item.read().location_name.clone()}</span>
                </div>
                <span class=PRICE_CLASS>{price}</span>
            </label>
            <div class=INSPECT_CLASS>
                {move || {
                    view! { <ItemInspectButton item=item.get() currency=currency.get() /> }
                }}
            </div>
        </li>
    }
}

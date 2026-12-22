use crate::components::item_label::{ItemLabel, NameFit};
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::copy::common::EMPTY;
use oi_core::items::tradeup_types::TradeUpOutcome;
use oi_core::tradeup::page_config::labels::{ODDS, OUTCOMES, PRICE, PROFIT};
use oi_core::utils::format::{format_chance, format_money};

const IMAGE_SIZE: u32 = 32;

/// Every item the picked contract can turn into, with its odds and what it would earn.
#[component]
pub fn TradeUpOutcomes(
    #[prop(into)] outcomes: Signal<Vec<TradeUpOutcome>>,
    #[prop(into)] input_cost: Signal<f64>,
    #[prop(into)] currency: Signal<String>,
) -> impl IntoView {
    let headings = [OUTCOMES, ODDS, PRICE, PROFIT]
        .map(|label| view! { <th class="h-9 px-4 font-normal">{label}</th> });
    let money = move |amount: Option<f64>| match amount {
        Some(amount) => format_money(amount, &currency.read()),
        None => EMPTY.to_owned(),
    };
    let row = move |item: Signal<TradeUpOutcome>| {
        let profit = move || item.read().price.map(|price| price - input_cost.get());
        view! {
            <tr class="border-b last:border-0 hover:bg-muted">
                <td class="px-4 py-1.5">
                    <ItemLabel
                        name=Signal::derive(move || item.read().name.clone())
                        image_url=Signal::derive(move || item.read().image_url.clone())
                        rarity_color=Signal::derive(move || item.read().rarity_color.clone())
                        size=IMAGE_SIZE
                        name_fit=NameFit::Wrap
                    />
                </td>
                <td class="px-4 tabular">{move || format_chance(item.read().probability)}</td>
                <td class="whitespace-nowrap px-4 tabular">{move || money(item.read().price)}</td>
                <td class="whitespace-nowrap px-4 tabular">{move || money(profit())}</td>
            </tr>
        }
    };
    let key = |_: usize, item: &TradeUpOutcome| (item.name.clone(), item.wear_name.clone());
    view! {
        <div class="overflow-x-auto rounded-lg border bg-card">
            <table class="w-full text-left text-sm">
                <thead class="border-b text-xs text-muted-foreground">
                    <tr>{headings}</tr>
                </thead>
                <tbody>{keyed(outcomes, key, row)}</tbody>
            </table>
        </div>
    }
}

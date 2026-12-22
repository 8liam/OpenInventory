use super::config::{
    CELL_CLASS, COLUMN_COUNT, GAIN_CLASS, ID_SEPARATOR, LOSS_CLASS, MONEY_CELL_CLASS, ROW_CLASS,
    details_id, rank,
};
use crate::components::button::Button;
use crate::components::tradeup_item_tile::{GRID_CLASS, TradeUpItemTile};
use crate::dom::aria;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::copy::common::EMPTY;
use oi_core::items::tradeup_types::{Refusable, TradeUpFinderResult, TradeUpOutcome};
use oi_core::items::types::ItemView;
use oi_core::tradeup::page_config::labels::{CONTRACT, INPUTS, OPEN, OUTCOMES};
use oi_core::utils::format::{format_money, format_percent};
use std::sync::Arc;

/// What tells one contract from another: the items that go into it.
pub fn contract_key(contract: &TradeUpFinderResult) -> String {
    contract.input_ids.join(ID_SEPARATOR)
}

pub fn outcomes(contract: &TradeUpFinderResult) -> &[TradeUpOutcome] {
    match &contract.odds {
        Refusable::Ready(odds) => &odds.outcomes,
        Refusable::Refused { .. } => &[],
    }
}

/// Whether an input or an outcome of the contract has `query`, in lower case, in its name.
pub fn mentions(contract: &TradeUpFinderResult, query: &str) -> bool {
    let inputs = contract.inputs.iter().map(|item| &item.name);
    let outcomes = outcomes(contract).iter().map(|item| &item.name);
    inputs
        .chain(outcomes)
        .any(|name| name.to_lowercase().contains(query))
}

/// Inputs of the same market item, counted, in the order they first appear.
fn grouped_inputs(inputs: &[ItemView]) -> Vec<(&ItemView, u32)> {
    let name = |item: &ItemView| {
        let market_name = item.market_hash_name.as_ref();
        market_name.unwrap_or(&item.name).clone()
    };
    let mut groups: Vec<(&ItemView, u32)> = Vec::new();
    for item in inputs {
        match groups
            .iter_mut()
            .find(|(known, _)| name(known) == name(item))
        {
            Some(group) => *group = (item, group.1 + 1),
            None => groups.push((item, 1)),
        }
    }
    groups
}

/// A contract's summary row, and the row of details it opens.
#[component]
pub fn ContractRows(
    /// Its place in the list, and the contract.
    ranked: Signal<(usize, Arc<TradeUpFinderResult>)>,
    #[prop(into)] currency: Signal<String>,
    #[prop(into)] open: Signal<bool>,
    on_toggle: Callback<()>,
    /// Loads the contract into the calculator.
    on_open: Callback<Arc<TradeUpFinderResult>>,
) -> impl IntoView {
    let index = Memo::new(move |_| ranked.read().0);
    let contract = Memo::new(move |_| Arc::clone(&ranked.read().1));
    let money = move |amount: f64| format_money(amount, &currency.read());
    let value_class = move || {
        let tone = if contract.read().profit >= 0.0 {
            GAIN_CLASS
        } else {
            LOSS_CLASS
        };
        cn!(MONEY_CELL_CLASS, tone)
    };
    let roi = move || {
        let contract = contract.read();
        if contract.input_cost > 0.0 {
            format_percent(contract.profit / contract.input_cost)
        } else {
            EMPTY.to_owned()
        }
    };
    let details = move || view! { <Details contract=contract.get() currency=currency.get() /> };
    view! {
        <tr class=ROW_CLASS on:click=move |_| on_toggle.run(())>
            <td class="px-2 sm:px-4">
                <button
                    type="button"
                    aria-expanded=move || aria(open.get())
                    aria-controls=move || details_id(index.get())
                    on:click=move |event| {
                        event.stop_propagation();
                        on_toggle.run(());
                    }
                    class="py-2 text-left"
                >
                    {move || format!("{CONTRACT} {}", rank(index.get()))}
                </button>
            </td>
            <td class=value_class>{move || money(contract.read().expected_value)}</td>
            <td class=MONEY_CELL_CLASS>{move || money(contract.read().input_cost)}</td>
            <td class=CELL_CLASS>{roi}</td>
        </tr>
        <tr id=move || details_id(index.get()) hidden=move || !open.get()>
            <td colspan=COLUMN_COUNT class="border-b p-4">
                {details}
                <div class="mt-4">
                    <Button small=true on:click=move |_| on_open.run(contract.get_untracked())>
                        {OPEN}
                    </Button>
                </div>
            </td>
        </tr>
    }
}

/// The contract's inputs and what they can turn into, as cards.
#[component]
fn Details(contract: Arc<TradeUpFinderResult>, currency: String) -> impl IntoView {
    let input = |(item, count): (&ItemView, u32)| {
        view! {
            <TradeUpItemTile
                name=item.name.clone()
                image_url=item.image_url.clone()
                rarity_color=item.rarity_color.clone()
                price=item.price
                currency=currency.clone()
                count=count
            />
        }
    };
    let outcome = |item: &TradeUpOutcome| {
        view! {
            <TradeUpItemTile
                name=item.name.clone()
                image_url=item.image_url.clone()
                rarity_color=item.rarity_color.clone()
                price=item.price
                currency=currency.clone()
                probability=item.probability
                input_cost=contract.input_cost
            />
        }
    };
    let inputs = grouped_inputs(&contract.inputs)
        .into_iter()
        .map(input)
        .collect_view();
    let outcomes = outcomes(&contract).iter().map(outcome).collect_view();
    view! {
        <div class="space-y-4">
            <section>
                <h3 class="mb-2 text-xs text-muted-foreground">{INPUTS}</h3>
                <ul class=GRID_CLASS>{inputs}</ul>
            </section>
            <section>
                <h3 class="mb-2 text-xs text-muted-foreground">{OUTCOMES}</h3>
                <ul class=GRID_CLASS>{outcomes}</ul>
            </section>
        </div>
    }
}

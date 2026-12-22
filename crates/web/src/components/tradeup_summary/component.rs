use leptos::prelude::*;
use oi_core::copy::common::EMPTY;
use oi_core::copy::tradeup::{EXPECTED_VALUE, INPUT_COST};
use oi_core::items::tradeup_types::TradeUpOdds;
use oi_core::items::types::ItemView;
use oi_core::tradeup::page_config::labels::{BEST, SEPARATOR, WORST};
use oi_core::utils::format::{format_chance, format_money};

/// What the picked contract costs and returns, and which collections it draws from.
#[component]
pub fn TradeUpSummary(
    #[prop(into)] result: Signal<TradeUpOdds>,
    #[prop(into)] inputs: Signal<Vec<ItemView>>,
) -> impl IntoView {
    let figures = move || {
        let result = result.read();
        let (best, worst) = price_range(&result).unzip();
        [
            (INPUT_COST, Some(result.input_cost)),
            (EXPECTED_VALUE, Some(result.expected_value)),
            (BEST, best),
            (WORST, worst),
        ]
        .map(|(label, value)| {
            let text = value.map(|value| format_money(value, &result.currency));
            view! {
                <div class="flex gap-2">
                    <dt class="text-muted-foreground">{label}</dt>
                    <dd class="tabular">{text.unwrap_or_else(|| EMPTY.to_owned())}</dd>
                </div>
            }
        })
        .collect_view()
    };
    view! {
        <div class="space-y-2 text-sm">
            <dl class="flex flex-wrap gap-x-6 gap-y-2">{figures}</dl>
            <p class="text-xs text-muted-foreground">{move || collection_shares(&inputs.read())}</p>
        </div>
    }
}

/// The highest and lowest outcome price; none unless every outcome has one.
fn price_range(result: &TradeUpOdds) -> Option<(f64, f64)> {
    let prices: Option<Vec<f64>> = result.outcomes.iter().map(|item| item.price).collect();
    let prices = prices?;
    let best = prices.iter().copied().reduce(f64::max)?;
    let worst = prices.iter().copied().reduce(f64::min)?;
    Some((best, worst))
}

/// "Mirage 66.67% · Dust 33.33%", in the order the collections first appear.
fn collection_shares(inputs: &[ItemView]) -> String {
    let mut counts: Vec<(&str, u32)> = Vec::new();
    for name in inputs.iter().filter_map(|input| input.collections.first()) {
        match counts.iter_mut().find(|(known, _)| known == name) {
            Some((_, count)) => *count += 1,
            None if name.is_empty() => {}
            None => counts.push((name, 1)),
        }
    }
    let share = |(name, count): (&str, u32)| {
        let ratio = f64::from(count) / inputs.len() as f64;
        format!("{name} {}", format_chance(ratio))
    };
    counts
        .into_iter()
        .map(share)
        .collect::<Vec<_>>()
        .join(SEPARATOR)
}

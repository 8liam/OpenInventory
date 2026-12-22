use super::text::{paragraph, text};
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, div, prelude::*, px};
use oi_core::copy::common::EMPTY;
use oi_core::copy::tradeup::{EXPECTED_VALUE, INPUT_COST};
use oi_core::items::listed_item::ListedItem;
use oi_core::items::tradeup_types::{TradeUpOdds, TradeUpOutcome};
use oi_core::tradeup::page_config::labels::{BEST, SEPARATOR, WORST};
use oi_core::utils::format::{format_chance, format_money};
use std::sync::Arc;

/// The lowest and the highest price, or `None` while the price of any outcome is unknown.
fn price_range(outcomes: &[TradeUpOutcome]) -> Option<(f64, f64)> {
    let prices: Option<Vec<f64>> = outcomes.iter().map(|outcome| outcome.price).collect();
    let prices = prices.filter(|prices| !prices.is_empty())?;
    let least = prices.iter().copied().fold(f64::INFINITY, f64::min);
    let most = prices.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    Some((least, most))
}

/// "The Clutch Collection 20.0% · The Chroma 2 Collection 80.0%": what part of the inputs is from
/// each collection, in the order they appear.
#[expect(clippy::cast_precision_loss, reason = "a trade-up has ten inputs")]
fn collection_shares(inputs: &[Arc<ListedItem>]) -> String {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    let names = inputs.iter().filter_map(|item| item.collections.first());
    for name in names.filter(|name| !name.is_empty()) {
        match counts.iter_mut().find(|(known, _)| known == name) {
            Some((_, count)) => *count += 1,
            None => counts.push((name, 1)),
        }
    }
    let shares = counts.iter().map(|(name, count)| {
        let share = *count as f64 / inputs.len() as f64;
        format!("{name} {}", format_chance(share))
    });
    shares.collect::<Vec<_>>().join(SEPARATOR)
}

/// The figures of the summary with their labels, the ones not known as `None`.
fn figures(odds: &TradeUpOdds) -> [(&'static str, Option<f64>); 4] {
    let range = price_range(&odds.outcomes);
    [
        (INPUT_COST, Some(odds.input_cost)),
        (EXPECTED_VALUE, Some(odds.expected_value)),
        (BEST, range.map(|(_, most)| most)),
        (WORST, range.map(|(least, _)| least)),
    ]
}

/// What the picked inputs cost and can turn into, as the server worked it out.
pub fn tradeup_summary(odds: &TradeUpOdds, inputs: &[Arc<ListedItem>], cx: &App) -> Div {
    let muted = colors(cx).muted_foreground;
    let figures = figures(odds).map(|(label, value)| {
        let value = value.map_or_else(
            || EMPTY.to_owned(),
            |value| format_money(value, &odds.currency),
        );
        div()
            .flex()
            .gap(px(8.0))
            .child(text(label).text_color(muted))
            .child(text(value).tabular())
    });
    let shares = paragraph(collection_shares(inputs), None);
    div()
        .type_sm()
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap_x(px(24.0))
                .gap_y(px(8.0))
                .children(figures),
        )
        .child(shares.mt(px(8.0)).type_xs().text_color(muted))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_items::test_item;

    fn outcome(price: Option<f64>) -> TradeUpOutcome {
        TradeUpOutcome {
            name: "AWP | Worm God".to_owned(),
            image_url: None,
            rarity_color: None,
            probability: 0.5,
            float: None,
            wear_name: "Field-Tested".to_owned(),
            price,
        }
    }

    #[test]
    fn the_best_and_worst_need_every_price() {
        let prices = |prices: &[Option<f64>]| {
            let outcomes: Vec<_> = prices.iter().map(|price| outcome(*price)).collect();
            price_range(&outcomes)
        };
        assert_eq!(prices(&[Some(2.0), Some(1.0), Some(3.0)]), Some((1.0, 3.0)));
        assert_eq!(prices(&[Some(2.0), None]), None);
        assert_eq!(prices(&[]), None);
    }

    #[test]
    fn every_figure_stands_beside_its_own_label() {
        let odds = TradeUpOdds {
            input_count: 10,
            selected: 10,
            chance_to_profit: 0.0,
            average_float: 0.0,
            input_cost: 5.0,
            expected_value: 2.5,
            outcomes: vec![outcome(Some(2.0)), outcome(Some(3.0))],
            currency: "USD".to_owned(),
        };
        assert_eq!(
            figures(&odds),
            [
                ("Input cost", Some(5.0)),
                ("Expected value", Some(2.5)),
                ("Best case", Some(3.0)),
                ("Worst case", Some(2.0)),
            ]
        );
    }

    #[test]
    fn collections_count_by_the_first_of_each_input() {
        let input = |collections: &[&str]| {
            let mut item = test_item("1", "AK-47");
            item.collections = collections.iter().map(|name| (*name).to_owned()).collect();
            Arc::new(ListedItem::new(item))
        };
        let inputs = [&["B"][..], &["A", "B"], &["B"], &[]].map(input);
        assert_eq!(collection_shares(&inputs), "B 50.0% · A 25.0%");
        assert_eq!(collection_shares(&[]), "");
    }
}

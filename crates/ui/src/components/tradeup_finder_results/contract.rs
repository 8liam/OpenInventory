//! What a contract is known by and is found by.

use oi_core::items::tradeup_types::{Refusable, TradeUpFinderResult, TradeUpOutcome};
use oi_core::items::types::ItemView;

const ID_SEPARATOR: &str = ":";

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

/// Whether an input or an outcome has `needle` in its name. It is in lower case.
pub fn mentions(contract: &TradeUpFinderResult, needle: &str) -> bool {
    let inputs = contract.inputs.iter().map(|item| &item.name);
    let outcomes = outcomes(contract).iter().map(|item| &item.name);
    let mut names = inputs.chain(outcomes);
    names.any(|name| name.to_lowercase().contains(needle))
}

/// The inputs of the same market item together, in the order they first appear, each with the last
/// of its items and how many there are.
pub fn grouped_inputs(inputs: &[ItemView]) -> Vec<(&ItemView, usize)> {
    fn name(item: &ItemView) -> &str {
        item.market_hash_name.as_deref().unwrap_or(&item.name)
    }
    let mut groups: Vec<(&ItemView, usize)> = Vec::new();
    for item in inputs {
        let mut known = groups.iter_mut();
        match known.find(|(known, _)| name(known) == name(item)) {
            Some(group) => *group = (item, group.1 + 1),
            None => groups.push((item, 1)),
        }
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_items::test_item;
    use oi_core::items::tradeup_types::TradeUpOdds;

    fn contract(odds: Refusable<TradeUpOdds>) -> TradeUpFinderResult {
        TradeUpFinderResult {
            input_ids: vec!["7".to_owned(), "8".to_owned()],
            inputs: vec![test_item("7", "MP7 | Armor Core")],
            input_cost: 1.0,
            expected_value: 2.0,
            profit: 1.0,
            odds,
        }
    }

    #[test]
    fn a_contract_is_found_by_what_goes_in_and_what_comes_out() {
        let outcome = TradeUpOutcome {
            name: "AWP | Worm God".to_owned(),
            image_url: None,
            rarity_color: None,
            probability: 1.0,
            float: None,
            wear_name: String::new(),
            price: None,
        };
        let found = contract(Refusable::Ready(TradeUpOdds {
            input_count: 10,
            selected: 10,
            chance_to_profit: 0.0,
            average_float: 0.0,
            input_cost: 1.0,
            expected_value: 2.0,
            outcomes: vec![outcome],
            currency: "USD".to_owned(),
        }));
        assert_eq!(contract_key(&found), "7:8");
        assert!(mentions(&found, "armor"));
        assert!(mentions(&found, "worm"));
        assert!(!mentions(&found, "redline"));
        let refused = contract(Refusable::Refused {
            reason: String::new(),
        });
        assert!(!mentions(&refused, "worm"));
    }

    #[test]
    fn inputs_are_counted_by_market_item() {
        let input = |id: &str, name: &str, market_name: Option<&str>| {
            let mut item = test_item(id, name);
            item.market_hash_name = market_name.map(str::to_owned);
            item
        };
        let inputs = [
            input("1", "A", Some("A (Field-Tested)")),
            input("2", "B", None),
            input("3", "A", Some("A (Field-Tested)")),
            input("4", "A", None),
        ];
        let groups = grouped_inputs(&inputs);
        let groups: Vec<_> = groups
            .iter()
            .map(|(item, count)| (item.id.as_str(), *count))
            .collect();
        assert_eq!(groups, [("3", 2), ("2", 1), ("4", 1)]);
    }
}

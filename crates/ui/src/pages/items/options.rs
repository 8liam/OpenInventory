//! The choices of the location and type pickers, counted over the items they would filter.

use super::accounts::KnownAccount;
use crate::components::data_table::compare_text;
use crate::components::item_collection::Place;
use crate::components::select::SelectOption;
use oi_core::copy::items::{ALL_LOCATIONS, ALL_TYPES};
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::format::format_integer;
use std::collections::HashMap;
use std::sync::Arc;

#[expect(clippy::cast_precision_loss, reason = "a number of items")]
fn counted<T>(value: T, label: &str, count: usize) -> SelectOption<T> {
    SelectOption {
        detail: Some(format_integer(count as f64).into()),
        ..SelectOption::new(value, label.to_owned())
    }
}

/// Every place the items are in, in the order they first come up. The ids of places repeat (every
/// inventory is "inventory"), so each account's get their own row, and with `owners` each names its
/// account.
pub fn location_options(
    items: &[&Arc<ListedItem>],
    owners: Option<&[KnownAccount]>,
) -> Vec<SelectOption<Option<Place>>> {
    let mut places: Vec<(&ListedItem, usize)> = Vec::new();
    let mut known: HashMap<(&str, &str), usize> = HashMap::new();
    for item in items {
        let place = (item.account_id.as_str(), item.location_id.as_str());
        let index = *known.entry(place).or_insert(places.len());
        match places.get_mut(index) {
            Some((_, count)) => *count += 1,
            None => places.push((item, 1)),
        }
    }
    let places = places.into_iter().map(|(item, count)| {
        let place = Place {
            account_id: item.account_id.clone(),
            location_id: item.location_id.clone(),
        };
        let mut owners = owners.into_iter().flatten();
        let owner = owners.find(|owner| owner.id == item.account_id);
        SelectOption {
            hint: owner.map(|owner| owner.name.clone()),
            ..counted(Some(place), &item.location_name, count)
        }
    });
    std::iter::once(counted(None, ALL_LOCATIONS, items.len()))
        .chain(places)
        .collect()
}

/// Every type of item there is, by name.
pub fn type_options(items: &[&Arc<ListedItem>]) -> Vec<SelectOption<Option<String>>> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for item in items {
        *counts.entry(&item.category).or_default() += 1;
    }
    let mut counts: Vec<(&str, usize)> = counts.into_iter().collect();
    counts.sort_by(|(a, _), (b, _)| compare_text(a, b));
    let types = counts.into_iter();
    let types = types.map(|(name, count)| counted(Some(name.to_owned()), name, count));
    std::iter::once(counted(None, ALL_TYPES, items.len()))
        .chain(types)
        .collect()
}

/// `pick` while it is still offered. A stale one filters nothing, so it never empties the page.
pub fn still_offered<T: Clone + Default + PartialEq>(pick: &T, options: &[SelectOption<T>]) -> T {
    let mut options = options.iter();
    let is_offered = options.any(|option| option.value == *pick);
    if is_offered {
        pick.clone()
    } else {
        T::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_items::test_item;
    use oi_core::items::types::ItemView;

    /// Items as "account place type".
    fn items(places: &[&str]) -> Vec<Arc<ListedItem>> {
        let item = |words: &&str| {
            let mut words = words.split(' ').map(str::to_owned);
            let mut next = || words.next().unwrap();
            let (account_id, location_id) = (next(), next());
            Arc::new(ListedItem::new(ItemView {
                location_name: format!("The {location_id}"),
                account_id,
                location_id,
                category: next(),
                ..test_item("id", "Name")
            }))
        };
        places.iter().map(item).collect()
    }

    fn shown<T>(options: &[SelectOption<T>]) -> Vec<String> {
        let words = options.iter().map(|option| {
            let hint = option.hint.as_deref().unwrap_or("-");
            format!(
                "{} {} {hint}",
                option.label,
                option.detail.as_deref().unwrap()
            )
        });
        words.collect()
    }

    #[test]
    fn counts_each_place_of_each_account() {
        let items = items(&[
            "1 box Knives",
            "1 inventory Rifles",
            "2 box Rifles",
            "1 box Agents",
        ]);
        let items: Vec<_> = items.iter().collect();
        let owners = [KnownAccount {
            id: "1".to_owned(),
            name: "Main".into(),
            label: None,
        }];
        assert_eq!(
            shown(&location_options(&items, Some(&owners))),
            [
                "All locations 4 -",
                "The box 2 Main",
                "The inventory 1 Main",
                "The box 1 -"
            ]
        );
        assert_eq!(shown(&location_options(&items, None))[1], "The box 2 -");
    }

    #[test]
    fn types_are_in_the_order_of_the_language() {
        let items = items(&["1 a rifles", "1 a Éclairs", "1 a Knives", "1 a rifles"]);
        let items: Vec<_> = items.iter().collect();
        assert_eq!(
            shown(&type_options(&items)),
            ["All types 4 -", "Éclairs 1 -", "Knives 1 -", "rifles 2 -"]
        );
    }

    #[test]
    fn a_choice_that_is_gone_filters_nothing() {
        let items = items(&["1 a Knives"]);
        let items: Vec<_> = items.iter().collect();
        let options = type_options(&items);
        let knives = Some("Knives".to_owned());
        assert_eq!(still_offered(&knives, &options), knives);
        assert_eq!(still_offered(&Some("Rifles".to_owned()), &options), None);
    }
}

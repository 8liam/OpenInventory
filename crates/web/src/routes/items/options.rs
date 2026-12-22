//! The choices of the location and type pickers, counted over the items they would filter.

use super::accounts::KnownAccount;
use crate::components::select::SelectOption;
use js_sys::{Array, JsString, Object};
use oi_core::copy::items as copy;
use oi_core::items::items_page_config::ALL_FILTER;
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::format::format_integer;
use std::collections::HashMap;
use std::sync::Arc;

type Items = [Arc<ListedItem>];

/// Between the account and the location in a location filter. SteamIDs are digits.
const LOCATION_SEPARATOR: char = ':';

fn counted(id: String, label: &str, count: usize) -> SelectOption {
    SelectOption {
        id,
        label: label.to_owned(),
        detail: Some(format_integer(count as f64)),
        ..SelectOption::default()
    }
}

/// Every place the items are in, in the order they first come up. Location ids repeat across
/// accounts (every inventory is "inventory"), so each account's get their own row, and with
/// `owners` each names its account.
pub fn location_options(
    items: &Items,
    owners: Option<&HashMap<String, KnownAccount>>,
) -> Vec<SelectOption> {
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
    let all = counted(ALL_FILTER.to_owned(), copy::ALL_LOCATIONS, items.len());
    let places = places.into_iter().map(|(item, count)| {
        let owner = owners.and_then(|owners| owners.get(&item.account_id));
        let id = format!(
            "{}{LOCATION_SEPARATOR}{}",
            item.account_id, item.location_id
        );
        SelectOption {
            hint: owner.map(|owner| owner.name.clone()),
            ..counted(id, &item.location_name, count)
        }
    });
    std::iter::once(all).chain(places).collect()
}

/// The account and location a location option stands for.
pub fn place_of(option_id: &str) -> Option<(&str, &str)> {
    option_id.split_once(LOCATION_SEPARATOR)
}

/// Every type of item there is, by name.
pub fn type_options(items: &Items) -> Vec<SelectOption> {
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for item in items {
        *counts.entry(&item.category).or_default() += 1;
    }
    let mut counts: Vec<(&str, usize)> = counts.into_iter().collect();
    let (locales, options) = (Array::new(), Object::new());
    counts.sort_by(|(a, _), (b, _)| {
        let order = JsString::from(*a).locale_compare(b, &locales, &options);
        order.cmp(&0)
    });
    let all = counted(ALL_FILTER.to_owned(), copy::ALL_TYPES, items.len());
    let types = counts.into_iter();
    let types = types.map(|(name, count)| counted(name.to_owned(), name, count));
    std::iter::once(all).chain(types).collect()
}

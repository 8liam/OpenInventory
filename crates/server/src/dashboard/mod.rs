//! The overview page's figures.

mod histories;
#[cfg(test)]
mod tests;

use std::cmp::Reverse;

use indexmap::IndexMap;
use oi_core::items::attached_value::attached_charms_value;
use oi_core::items::dashboard_types::{
    Dashboard, DashboardInsights, DashboardTotals, FloatHighlight, HistoryPoint, Holding,
    LocationSlice, Slice, ValueChange,
};
use oi_core::items::item_key::item_row_key;
use oi_core::items::types::{INVENTORY_LOCATION_ID, ItemView};
use oi_core::storage::config::dashboard::{
    DAY_MS, HIGHLIGHT_COUNT, STACK_MIN_COUNT, TOP_HOLDING_COUNT, WEAR_ORDER,
};

use crate::db::ValueSnapshot;

pub use histories::merge_histories;

const UNKNOWN_LABEL: &str = "Other";
const WEEK_MS: i64 = 7 * DAY_MS;
const MONTH_MS: i64 = 30 * DAY_MS;

/// What a set of items is worth. Unpriced items count as nothing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ValueSummary {
    pub inventory_value: f64,
    pub storage_value: f64,
    pub total_value: f64,
}

pub fn summarize_value<'a>(items: impl IntoIterator<Item = &'a ItemView>) -> ValueSummary {
    let (mut inventory_value, mut storage_value) = (0.0, 0.0);
    for item in items {
        let price = item.price.unwrap_or(0.0);
        if item.location_id == INVENTORY_LOCATION_ID {
            inventory_value += price;
        } else {
            storage_value += price;
        }
    }
    ValueSummary {
        inventory_value,
        storage_value,
        total_value: inventory_value + storage_value,
    }
}

/// Adds an item to the slice under `key`, which keeps the label and colour of its first item.
fn add_to<'a>(
    slices: &mut IndexMap<&'a str, Slice>,
    key: &'a str,
    label: &str,
    price: f64,
    color: Option<&str>,
) {
    let slice = slices.entry(key).or_insert_with(|| Slice {
        label: label.to_owned(),
        value: 0.0,
        count: 0,
        color: color.filter(|color| !color.is_empty()).map(str::to_owned),
    });
    slice.value += price;
    slice.count += 1;
}

/// Most valuable first; ties keep the order their labels were met in.
fn by_value(slices: IndexMap<&str, Slice>) -> Vec<Slice> {
    let mut slices: Vec<Slice> = slices.into_values().collect();
    slices.sort_by(|a, b| b.value.total_cmp(&a.value));
    slices
}

/// Value change versus the newest snapshot at least `window_ms` old; `None` when history is too
/// short.
fn change_since(
    history: &[ValueSnapshot],
    current: f64,
    now_ms: i64,
    window_ms: i64,
) -> Option<f64> {
    let mut old_enough = history.iter().rev();
    let baseline = old_enough.find(|snapshot| snapshot.taken_at <= now_ms - window_ms)?;
    Some(current - baseline.total_value)
}

/// Copies of the same item added up, in the order they were first met.
fn holdings(items: &[&ItemView]) -> Vec<Holding> {
    let mut stacks: IndexMap<&str, Holding> = IndexMap::new();
    for item in items {
        let price = item.price.unwrap_or(0.0);
        let key = item.market_hash_name.as_deref().unwrap_or(&item.name);
        let stack = stacks.entry(key).or_insert_with(|| Holding {
            name: item.name.clone(),
            image_url: item.image_url.clone(),
            rarity_color: item.rarity_color.clone(),
            count: 0,
            unit_price: price,
            total_value: 0.0,
        });
        stack.count += 1;
        stack.total_value += price;
    }
    stacks.into_values().collect()
}

fn to_highlight((item, wear): &(&ItemView, f64)) -> FloatHighlight {
    FloatHighlight {
        id: item_row_key(item),
        name: item.name.clone(),
        wear: *wear,
        image_url: item.image_url.clone(),
        rarity_color: item.rarity_color.clone(),
        price: item.price,
    }
}

pub struct DashboardInput<'a> {
    pub items: &'a [&'a ItemView],
    /// Oldest first.
    pub history: &'a [ValueSnapshot],
    pub currency: &'a str,
    pub price_updated_at: Option<i64>,
    pub units_loaded: u32,
    pub units_total: u32,
    pub now_ms: i64,
}

pub fn build_dashboard(input: &DashboardInput<'_>) -> Dashboard {
    let DashboardInput {
        items,
        history,
        now_ms,
        ..
    } = *input;
    let totals = summarize_value(items.iter().copied());
    let ValueSummary {
        inventory_value,
        storage_value,
        total_value,
    } = totals;
    let charms = items.iter().map(|item| attached_charms_value(item));

    let mut category = IndexMap::new();
    let mut rarity = IndexMap::new();
    let mut wear = IndexMap::new();
    let mut location = IndexMap::new();
    for item in items {
        let price = item.price.unwrap_or(0.0);
        add_to(&mut category, &item.category, &item.category, price, None);
        let rarity_name = item.rarity_name.as_deref().unwrap_or(UNKNOWN_LABEL);
        let color = item.rarity_color.as_deref();
        add_to(&mut rarity, rarity_name, rarity_name, price, color);
        if let Some(name) = item.wear_name.as_deref().filter(|name| !name.is_empty()) {
            add_to(&mut wear, name, name, price, None);
        }
        let (id, name) = (&item.location_id, &item.location_name);
        add_to(&mut location, id, name, price, None);
    }

    let mut by_location: Vec<LocationSlice> = location
        .into_iter()
        .map(|(id, slice)| LocationSlice {
            id: id.to_owned(),
            slice,
        })
        .collect();
    by_location.sort_by(|a, b| {
        let elsewhere = |place: &LocationSlice| place.id != INVENTORY_LOCATION_ID;
        let order = elsewhere(a).cmp(&elsewhere(b));
        order.then(b.slice.value.total_cmp(&a.slice.value))
    });

    let mut holdings = holdings(items);
    holdings.sort_by(|a, b| b.total_value.total_cmp(&a.total_value));
    // Stable, so equal counts stay most valuable first.
    let mut stacks: Vec<&Holding> = holdings
        .iter()
        .filter(|holding| holding.count >= STACK_MIN_COUNT)
        .collect();
    stacks.sort_by_key(|holding| Reverse(holding.count));

    let mut by_wear: Vec<(&ItemView, f64)> = items
        .iter()
        .filter_map(|item| Some((*item, item.wear?)))
        .collect();
    by_wear.sort_by(|a, b| a.1.total_cmp(&b.1));

    let change = |window_ms| change_since(history, total_value, now_ms, window_ms);
    let past = history.iter().map(|snapshot| HistoryPoint {
        taken_at: snapshot.taken_at,
        total_value: snapshot.total_value,
        inventory_value: snapshot.inventory_value,
        storage_value: snapshot.storage_value,
    });
    let present = HistoryPoint {
        taken_at: now_ms,
        total_value,
        inventory_value,
        storage_value,
    };

    Dashboard {
        currency: input.currency.to_owned(),
        price_updated_at: input.price_updated_at,
        totals: DashboardTotals {
            value: total_value,
            item_count: u32::try_from(items.len()).unwrap_or(u32::MAX),
            inventory_value,
            storage_value,
            charms_value: charms.fold(0.0, |sum, value| sum + value.unwrap_or(0.0)),
            units_loaded: input.units_loaded,
            units_total: input.units_total,
        },
        change: ValueChange {
            day: change(DAY_MS),
            week: change(WEEK_MS),
            month: change(MONTH_MS),
        },
        history: past.chain([present]).collect(),
        by_category: by_value(category),
        by_rarity: by_value(rarity),
        by_wear: WEAR_ORDER
            .iter()
            .filter_map(|name| wear.shift_remove(name))
            .collect(),
        by_location,
        insights: DashboardInsights {
            lowest_floats: by_wear
                .iter()
                .take(HIGHLIGHT_COUNT)
                .map(to_highlight)
                .collect(),
            highest_floats: by_wear
                .iter()
                .rev()
                .take(HIGHLIGHT_COUNT)
                .map(to_highlight)
                .collect(),
            stacks: stacks.into_iter().take(HIGHLIGHT_COUNT).cloned().collect(),
        },
        top_holdings: {
            holdings.truncate(TOP_HOLDING_COUNT);
            holdings
        },
    }
}

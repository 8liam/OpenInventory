use oi_core::items::types::CharmView;

use super::*;
use crate::test_support::{NOW, item_view};

fn item(id: &str, edit: impl FnOnce(&mut ItemView)) -> ItemView {
    let mut item = ItemView {
        name: format!("Item {id}"),
        market_hash_name: Some(format!("Item {id} (Factory New)")),
        rarity_color: Some("#fff".to_owned()),
        rarity_name: Some("Mil-Spec".to_owned()),
        category: "Rifle".to_owned(),
        price: Some(10.0),
        ..item_view(id)
    };
    edit(&mut item);
    item
}

fn priced(id: &str, price: f64) -> ItemView {
    item(id, |item| item.price = Some(price))
}

fn stored(id: &str, price: f64, unit: &str) -> ItemView {
    item(id, |item| {
        item.price = Some(price);
        item.location_id = unit.to_owned();
        item.location_name = "Unit".to_owned();
    })
}

fn snapshot(age_ms: i64, total_value: f64) -> ValueSnapshot {
    ValueSnapshot {
        taken_at: NOW - age_ms,
        total_value,
        inventory_value: total_value,
        storage_value: 0.0,
        item_count: 1,
    }
}

fn build(items: &[ItemView], history: &[ValueSnapshot]) -> Dashboard {
    build_dashboard(&DashboardInput {
        items: &items.iter().collect::<Vec<_>>(),
        history,
        currency: "USD",
        price_updated_at: None,
        units_loaded: 1,
        units_total: 1,
        now_ms: NOW,
    })
}

fn figures(slices: &[Slice]) -> Vec<(&str, f64, u32)> {
    slices
        .iter()
        .map(|slice| (slice.label.as_str(), slice.value, slice.count))
        .collect()
}

#[test]
fn value_splits_inventory_from_storage_and_unpriced_items_are_worth_nothing() {
    let items = [
        priced("a", 5.0),
        item("b", |item| item.price = None),
        stored("c", 20.0, "unit-1"),
    ];
    assert_eq!(
        summarize_value(&items),
        ValueSummary {
            inventory_value: 5.0,
            storage_value: 20.0,
            total_value: 25.0
        }
    );
}

#[test]
fn a_change_is_against_the_newest_snapshot_at_least_one_window_old() {
    let history = [
        snapshot(40 * DAY_MS, 10.0),
        snapshot(8 * DAY_MS, 40.0),
        snapshot(2 * DAY_MS, 70.0),
        snapshot(DAY_MS, 90.0),
        snapshot(1000, 99.0),
    ];
    assert_eq!(
        build(&[priced("a", 100.0)], &history).change,
        ValueChange {
            day: Some(10.0),
            week: Some(60.0),
            month: Some(90.0)
        }
    );
}

#[test]
fn a_change_needs_enough_history_and_can_be_negative() {
    let young = build(&[priced("a", 50.0)], &[snapshot(1000, 60.0)]);
    assert_eq!(young.change.day, None);
    let dropped = build(&[priced("a", 50.0)], &[snapshot(2 * DAY_MS, 80.0)]);
    assert_eq!(dropped.change.day, Some(-30.0));
    assert_eq!(dropped.change.week, None);
}

#[test]
fn history_ends_with_a_point_for_the_current_totals() {
    let items = [priced("a", 7.0), stored("b", 3.0, "unit-1")];
    let dashboard = build(&items, &[snapshot(DAY_MS, 1.0)]);
    assert_eq!(dashboard.history.len(), 2);
    assert_eq!(
        dashboard.history[1],
        HistoryPoint {
            taken_at: NOW,
            total_value: 10.0,
            inventory_value: 7.0,
            storage_value: 3.0
        }
    );
    assert_eq!(dashboard.totals.item_count, 2);
}

#[test]
fn slices_are_sorted_by_value_and_unknown_rarity_is_other() {
    let items = [
        item("a", |item| {
            item.price = Some(5.0);
            item.rarity_name = None;
            item.rarity_color = None;
        }),
        item("b", |item| {
            item.price = Some(500.0);
            item.category = "Knife".to_owned();
        }),
        priced("c", 20.0),
    ];
    let dashboard = build(&items, &[]);
    assert_eq!(
        figures(&dashboard.by_category),
        [("Knife", 500.0, 1), ("Rifle", 25.0, 2)]
    );
    assert_eq!(
        figures(&dashboard.by_rarity),
        [("Mil-Spec", 520.0, 2), ("Other", 5.0, 1)]
    );
    assert_eq!(dashboard.by_rarity[0].color.as_deref(), Some("#fff"));
    assert_eq!(dashboard.by_rarity[1].color, None);
}

#[test]
fn wears_follow_their_own_order_and_items_without_one_are_skipped() {
    let worn = |id, wear: Option<&str>, price| {
        item(id, |item| {
            item.wear_name = wear.map(str::to_owned);
            item.price = Some(price);
        })
    };
    let dashboard = build(
        &[
            worn("a", Some("Battle-Scarred"), 1.0),
            worn("b", Some("Factory New"), 2.0),
            worn("c", Some("Factory New"), 3.0),
            worn("d", None, 99.0),
        ],
        &[],
    );
    assert_eq!(
        figures(&dashboard.by_wear),
        [("Factory New", 5.0, 2), ("Battle-Scarred", 1.0, 1)]
    );
}

#[test]
fn the_inventory_comes_first_then_units_by_value() {
    let items = [
        stored("b", 5.0, "u-small"),
        priced("a", 1.0),
        stored("c", 50.0, "u-big"),
    ];
    let dashboard = build(&items, &[]);
    let places: Vec<&str> = dashboard
        .by_location
        .iter()
        .map(|l| l.id.as_str())
        .collect();
    assert_eq!(places, ["inventory", "u-big", "u-small"]);
}

#[test]
fn copies_stack_by_market_name_and_a_stack_takes_two() {
    let named = |id, name: &str, price| {
        item(id, |item| {
            item.name = name.to_owned();
            item.market_hash_name = Some(name.to_owned());
            item.price = Some(price);
        })
    };
    let dashboard = build(
        &[
            named("a", "Case", 2.0),
            named("b", "Case", 2.0),
            named("c", "Case", 2.0),
            named("d", "Knife", 1000.0),
        ],
        &[],
    );
    let held: Vec<_> = dashboard
        .top_holdings
        .iter()
        .map(|h| (h.name.as_str(), h.count, h.total_value, h.unit_price))
        .collect();
    assert_eq!(held, [("Knife", 1, 1000.0, 1000.0), ("Case", 3, 6.0, 2.0)]);
    assert_eq!(dashboard.insights.stacks.len(), 1);
    assert_eq!(dashboard.insights.stacks[0].name, "Case");
}

#[test]
fn float_highlights_are_ordered_and_capped() {
    let mut items: Vec<_> = (0..8)
        .map(|i| {
            item(&format!("f{i}"), |item| {
                item.wear = Some(f64::from(i) / 10.0)
            })
        })
        .collect();
    items.push(item("nofloat", |_| {}));
    let insights = build(&items, &[]).insights;
    let wears = |list: &[FloatHighlight]| list.iter().map(|f| f.wear).collect::<Vec<_>>();
    assert_eq!(wears(&insights.lowest_floats), [0.0, 0.1, 0.2, 0.3, 0.4]);
    assert_eq!(wears(&insights.highest_floats), [0.7, 0.6, 0.5, 0.4, 0.3]);
}

#[test]
fn an_empty_inventory_has_a_dashboard_of_zeroes() {
    let dashboard = build(&[], &[]);
    assert_eq!(dashboard.totals.value, 0.0);
    assert!(dashboard.by_category.is_empty());
    assert!(dashboard.top_holdings.is_empty());
}

#[test]
fn charm_value_is_reported_on_its_own_and_never_added_to_the_total() {
    let charm = |price| CharmView {
        name: "Charm".to_owned(),
        image_url: None,
        pattern: None,
        video_url: None,
        market_hash_name: Some("Charm | A".to_owned()),
        price,
    };
    let items = [
        item("a", |item| item.charms = vec![charm(Some(4.0))]),
        item("b", |item| {
            item.charms = vec![charm(Some(1.5)), charm(None)]
        }),
    ];
    let totals = build(&items, &[]).totals;
    assert_eq!((totals.charms_value, totals.value), (5.5, 20.0));
}

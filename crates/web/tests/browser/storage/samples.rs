//! What the storage tests share.

use crate::items::samples::listed;
use crate::support::fixtures::item;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::ItemView;
use oi_core::organiser::plan::compute_plan;
use oi_core::organiser::types::{
    ConditionKind, MovePlan, OrganiserRule, PlanInput, PlannerItem, RuleCondition,
};
use oi_core::storage::types::StorageUnit;
use oi_web::signals::Outcome;
use std::sync::Arc;

pub type Items = Vec<Arc<ListedItem>>;

pub fn unit(id: &str, name: &str, item_count: u32) -> StorageUnit {
    StorageUnit {
        id: id.to_owned(),
        name: name.to_owned(),
        item_count,
        loaded: true,
    }
}

/// `makeItem` with an id and a place.
pub fn item_in(id: &str, location_id: &str) -> ItemView {
    ItemView {
        id: id.to_owned(),
        location_id: location_id.to_owned(),
        ..item()
    }
}

pub fn list(items: impl IntoIterator<Item = ItemView>) -> Items {
    items.into_iter().map(listed).collect()
}

pub fn condition(kind: ConditionKind, value: &str) -> RuleCondition {
    RuleCondition {
        kind,
        value: value.to_owned(),
    }
}

pub fn plan(items: &[ItemView], units: &[StorageUnit], rules: &[OrganiserRule]) -> MovePlan {
    let items: Vec<PlannerItem<'_>> = items.iter().map(PlannerItem::from).collect();
    compute_plan(&PlanInput {
        items: &items,
        units,
        rules,
    })
}

/// A rename that always works.
pub async fn renamed(_: String) -> Outcome {
    Ok(())
}

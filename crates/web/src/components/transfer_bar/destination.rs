//! Where a selection comes from and where it can go.

use super::config::{BUSY, CHOOSE, INVENTORY, MIXED, NO_DESTINATION, too_many, unit_label};
use crate::components::select::SelectOption;
use oi_core::copy::accounts::MIXED_ACCOUNTS;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::INVENTORY_LOCATION_ID;
use oi_core::storage::config::storage_limits::{MAX_ITEMS_PER_TRANSFER, UNIT_CAPACITY};
use oi_core::storage::types::StorageUnit;
use std::sync::Arc;

/// The one account and the one place all selected items are in, if they agree.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Origin {
    pub account_id: Option<String>,
    pub from: Option<String>,
}

/// The value all of `values` share.
fn shared<'a>(mut values: impl Iterator<Item = &'a str>) -> Option<String> {
    let first = values.next()?;
    values.all(|value| value == first).then(|| first.to_owned())
}

impl Origin {
    pub fn of(selected: &[Arc<ListedItem>]) -> Self {
        Self {
            account_id: shared(selected.iter().map(|item| item.account_id.as_str())),
            from: shared(selected.iter().map(|item| item.location_id.as_str())),
        }
    }

    fn is_from(&self, location: &str) -> bool {
        self.from.as_deref() == Some(location)
    }

    /// Whether going to `destination` takes every item through the inventory.
    pub fn passes_inventory(&self, destination: &str) -> bool {
        self.from.is_some()
            && !self.is_from(INVENTORY_LOCATION_ID)
            && destination != NO_DESTINATION
            && destination != INVENTORY_LOCATION_ID
    }

    /// Why nothing can move now.
    pub fn blocker(&self, count: usize, busy: bool) -> Option<String> {
        if self.account_id.is_none() {
            Some(MIXED_ACCOUNTS.to_owned())
        } else if self.from.is_none() {
            Some(MIXED.to_owned())
        } else if count > MAX_ITEMS_PER_TRANSFER {
            Some(too_many(MAX_ITEMS_PER_TRANSFER))
        } else {
            busy.then(|| BUSY.to_owned())
        }
    }

    /// Everywhere `count` items can go. A unit without room for them all is there, but disabled.
    pub fn destinations(&self, units: &[StorageUnit], count: usize) -> Vec<SelectOption> {
        let choose = SelectOption {
            id: NO_DESTINATION.to_owned(),
            label: CHOOSE.to_owned(),
            ..SelectOption::default()
        };
        let inventory = (!self.is_from(INVENTORY_LOCATION_ID)).then(|| SelectOption {
            id: INVENTORY_LOCATION_ID.to_owned(),
            label: INVENTORY.to_owned(),
            disabled: Some(false),
            ..SelectOption::default()
        });
        let units = units.iter().filter(|unit| !self.is_from(&unit.id));
        let units = units.map(|unit| {
            let full = unit.item_count as usize + count > UNIT_CAPACITY as usize;
            SelectOption {
                id: unit.id.clone(),
                label: unit_label(&unit.name, unit.item_count, UNIT_CAPACITY, full),
                disabled: Some(full),
                ..SelectOption::default()
            }
        });
        std::iter::once(choose)
            .chain(inventory)
            .chain(units)
            .collect()
    }
}

/// A place's name; empty for a unit that is gone.
pub fn location_name(id: &str, units: &[StorageUnit]) -> String {
    if id == INVENTORY_LOCATION_ID {
        return INVENTORY.to_owned();
    }
    let unit = units.iter().find(|unit| unit.id == id);
    unit.map(|unit| unit.name.clone()).unwrap_or_default()
}

/// Whether `id` is a place the items can go.
pub fn is_open(id: &str, destinations: &[SelectOption]) -> bool {
    let mut destinations = destinations.iter();
    id != NO_DESTINATION
        && destinations.any(|option| option.id == id && option.disabled != Some(true))
}

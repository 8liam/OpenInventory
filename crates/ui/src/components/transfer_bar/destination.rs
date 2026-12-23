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
    pub fn destinations(&self, units: &[StorageUnit], count: usize) -> Vec<SelectOption<String>> {
        let choose = SelectOption::new(NO_DESTINATION.to_owned(), CHOOSE);
        let inventory = (!self.is_from(INVENTORY_LOCATION_ID))
            .then(|| SelectOption::new(INVENTORY_LOCATION_ID.to_owned(), INVENTORY));
        let units = units.iter().filter(|unit| !self.is_from(&unit.id));
        let units = units.map(|unit| {
            let full = unit.item_count as usize + count > UNIT_CAPACITY as usize;
            let label = unit_label(&unit.name, unit.item_count, UNIT_CAPACITY, full);
            SelectOption {
                disabled: full,
                ..SelectOption::new(unit.id.clone(), label)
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
pub fn is_open(id: &str, destinations: &[SelectOption<String>]) -> bool {
    let mut destinations = destinations.iter();
    id != NO_DESTINATION && destinations.any(|option| option.value == id && !option.disabled)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::test_items::test_item;
    use oi_core::items::types::ItemView;

    /// An item of `account` that is in `location`.
    fn item(account: &str, location: &str) -> Arc<ListedItem> {
        Arc::new(ListedItem::new(ItemView {
            account_id: account.to_owned(),
            location_id: location.to_owned(),
            ..test_item("item", "Name")
        }))
    }

    fn unit(id: &str, item_count: u32) -> StorageUnit {
        StorageUnit {
            id: id.to_owned(),
            name: format!("Unit {id}"),
            item_count,
            loaded: true,
        }
    }

    #[test]
    fn a_selection_moves_only_from_one_place_of_one_account() {
        let blocker = |items: &[Arc<ListedItem>]| Origin::of(items).blocker(items.len(), false);
        assert_eq!(blocker(&[item("1", "a"), item("1", "a")]), None);
        assert_eq!(
            blocker(&[item("1", "a"), item("1", "b")]).as_deref(),
            Some("Select items from one location at a time to move them.")
        );
        assert_eq!(
            blocker(&[item("1", "inventory"), item("2", "inventory")]).as_deref(),
            Some("Select items from one account at a time to move them.")
        );
    }

    #[test]
    fn a_running_transfer_and_too_many_items_stop_a_move() {
        let origin = Origin::of(&[item("1", "a")]);
        assert_eq!(origin.blocker(1000, false), None);
        assert_eq!(
            origin.blocker(1001, false).as_deref(),
            Some("You can move up to 1000 items at once.")
        );
        assert_eq!(
            origin.blocker(1, true).as_deref(),
            Some("A transfer is running.")
        );
    }

    #[test]
    fn a_unit_without_room_for_all_cannot_be_chosen() {
        let origin = Origin::of(&[item("1", "a")]);
        let units = [unit("a", 5), unit("b", 998), unit("c", 999)];
        let destinations = origin.destinations(&units, 2);
        let labels: Vec<_> = destinations
            .iter()
            .map(|option| option.label.as_ref())
            .collect();
        assert_eq!(
            labels,
            [
                "Choose destination",
                "Inventory",
                "Unit b (998/1000)",
                "Unit c (999/1000) \u{b7} full"
            ]
        );
        let open = |id: &str| is_open(id, &destinations);
        assert!(open("inventory") && open("b"));
        assert!(!open("a") && !open("c") && !open(""));
    }

    #[test]
    fn only_a_move_between_two_units_passes_the_inventory() {
        let unit = Origin::of(&[item("1", "a")]);
        assert!(unit.passes_inventory("b"));
        assert!(!unit.passes_inventory("inventory") && !unit.passes_inventory(""));
        assert!(!Origin::of(&[item("1", "inventory")]).passes_inventory("b"));
    }
}

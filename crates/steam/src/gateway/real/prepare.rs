//! Checking a move against live state (items still there, destination has room).

use std::collections::HashMap;
use std::sync::Arc;

use oi_core::items::types::INVENTORY_LOCATION_ID;
use oi_core::storage::config::storage_limits::UNIT_CAPACITY;

use super::super::config::{INVENTORY_NAME, message};
use super::super::request::{MoveStep, count, no_room};
use super::context::{Context, Items};
use crate::gateway::UserFacingError;
use crate::{GcItem, ItemId};

/// One end of a move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Place {
    Inventory,
    Unit(ItemId),
}

/// A validated move, with the live facts the run and the resync afterwards need.
#[derive(Debug, PartialEq)]
pub(super) struct PreparedTransfer {
    pub from: Place,
    pub to: Place,
    pub from_name: String,
    pub to_name: String,
    /// In the order they were asked for, each once.
    pub items: Vec<Arc<GcItem>>,
    pub source_count: u32,
    pub destination_count: u32,
}

/// Only the way the GC writes an id. `+7` and `007` parse too, but they name no item.
pub(super) fn parse_id(text: &str) -> Option<ItemId> {
    let id: ItemId = text.parse().ok()?;
    (id.to_string() == text).then_some(id)
}

impl Context {
    fn place(&self, location: &str) -> Result<(Place, String), UserFacingError> {
        if location == INVENTORY_LOCATION_ID {
            return Ok((Place::Inventory, INVENTORY_NAME.to_owned()));
        }
        parse_id(location)
            .and_then(|id| self.snapshot.unit(id))
            .map(|unit| (Place::Unit(unit.id), unit.name))
            .ok_or_else(|| UserFacingError::not_found(message::UNIT_NOT_FOUND))
    }

    fn items_at(&self, place: Place) -> Option<Items> {
        match place {
            Place::Inventory => Some(self.loose_inventory().into()),
            Place::Unit(unit) => self.contents_of(unit),
        }
    }

    pub(super) fn prepare(&self, step: MoveStep<'_>) -> Result<PreparedTransfer, UserFacingError> {
        let item_ids = step.selection()?;
        let (from, from_name) = self.place(step.from)?;
        let (to, to_name) = self.place(step.to)?;
        let source = self
            .items_at(from)
            .ok_or_else(|| UserFacingError::conflict(message::UNIT_NOT_LOADED))?;
        let by_id: HashMap<ItemId, &Arc<GcItem>> =
            source.iter().map(|item| (item.id, item)).collect();
        let items = item_ids
            .into_iter()
            .map(|id| by_id.get(&parse_id(id)?).map(|item| Arc::clone(item)))
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| UserFacingError::conflict(message::ITEMS_GONE))?;
        let destination_count = self.check_room(to, &to_name, items.len())?;
        Ok(PreparedTransfer {
            source_count: count(source.len()),
            from,
            to,
            from_name,
            to_name,
            items,
            destination_count,
        })
    }

    /// How many items the destination holds now, if `adding` more fit.
    fn check_room(&self, to: Place, name: &str, adding: usize) -> Result<u32, UserFacingError> {
        let Place::Unit(unit) = to else {
            return Ok(0);
        };
        let held = match self.contents_of(unit) {
            Some(items) => count(items.len()),
            None => self.snapshot.unit(unit).map_or(0, |unit| unit.item_count),
        };
        // Signed, because a unit can report more than fits.
        let room = i64::from(UNIT_CAPACITY) - i64::from(held);
        if i64::from(count(adding)) > room {
            return Err(no_room(name, room));
        }
        Ok(held)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_id_as_the_gc_writes_it_names_an_item() {
        assert_eq!(parse_id("30355550178"), Some(ItemId(30_355_550_178)));
        for text in ["", "+7", "007", "7 ", "-7", "18446744073709551616", "x"] {
            assert_eq!(parse_id(text), None, "{text:?}");
        }
    }
}

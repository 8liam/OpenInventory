//! What a fixture account holds, and whether a move of it may start.

use std::collections::HashMap;
use std::sync::Arc;

use oi_core::items::types::INVENTORY_LOCATION_ID;
use oi_core::storage::config::storage_limits::UNIT_CAPACITY;
use oi_core::storage::types::{AuthState, PlanProgress, TransferState};

use super::files::{AccountSetup, UnitFixture};
use crate::GcItem;
use crate::gateway::UserFacingError;
use crate::gateway::config::{INVENTORY_NAME, message};
use crate::gateway::request::{MoveStep, count, no_room};
use crate::gc::{GcAttribute, ValueBytes};

pub(super) struct State {
    pub connected: bool,
    pub auth: AuthState,
    pub transfer: TransferState,
    pub inventory: Vec<Arc<GcItem>>,
    pub units: Vec<UnitFixture>,
    /// Which offer each Terminal is at; its first when it is not in here.
    pub offer_index: HashMap<String, usize>,
}

/// Names and size of a move that may start.
pub(super) struct Checked {
    from_name: String,
    to_name: String,
    pub items: u32,
}

/// `item` with the attribute set, after all the others.
fn with_attribute(item: &GcItem, def_index: u32, value: u32) -> GcItem {
    let mut item = item.clone();
    item.attribute
        .retain(|attribute| attribute.def_index != Some(def_index));
    item.attribute.push(GcAttribute {
        def_index: Some(def_index),
        value_bytes: Some(ValueBytes(value.to_le_bytes().to_vec())),
        value: None,
    });
    item
}

impl State {
    pub(super) fn is_ready(&self) -> bool {
        matches!(self.auth, AuthState::Ready { .. })
    }

    pub(super) fn unit(&self, id: &str) -> Option<&UnitFixture> {
        self.units.iter().find(|unit| unit.id == id)
    }

    fn place_name(&self, id: &str) -> Result<String, UserFacingError> {
        if id == INVENTORY_LOCATION_ID {
            return Ok(INVENTORY_NAME.to_owned());
        }
        self.unit(id)
            .map(|unit| unit.name.clone())
            .ok_or_else(|| UserFacingError::not_found(message::UNIT_NOT_FOUND))
    }

    pub(super) fn set_item_attribute(&mut self, item_id: &str, def_index: u32, value: u32) {
        let mut items = self.inventory.iter_mut();
        if let Some(item) = items.find(|item| item.id.to_string() == item_id) {
            *item = Arc::new(with_attribute(item, def_index, value));
        }
    }

    /// The checks of the real gateway, in its order and with its messages.
    pub(super) fn check(
        &self,
        setup: &AccountSetup,
        step: MoveStep<'_>,
    ) -> Result<Checked, UserFacingError> {
        if matches!(self.transfer, TransferState::Running { .. }) {
            return Err(UserFacingError::conflict(message::TRANSFER_RUNNING));
        }
        let item_ids = step.selection()?;
        let from_name = self.place_name(step.from)?;
        let to_name = self.place_name(step.to)?;
        let source = match self.unit(step.from) {
            None => &self.inventory[..],
            Some(unit) if setup.is_loaded(unit) => &unit.items,
            Some(_) => return Err(UserFacingError::conflict(message::UNIT_NOT_LOADED)),
        };
        let is_there = |id: &&str| source.iter().any(|item| item.id.to_string() == **id);
        if !item_ids.iter().all(is_there) {
            return Err(UserFacingError::conflict(message::ITEMS_GONE));
        }
        let items = count(item_ids.len());
        if let Some(unit) = self.unit(step.to) {
            let room = i64::from(UNIT_CAPACITY) - i64::from(unit.item_count);
            if i64::from(items) > room {
                return Err(no_room(&to_name, room));
            }
        }
        Ok(Checked {
            from_name,
            to_name,
            items,
        })
    }
}

impl Checked {
    pub(super) fn started(&self, total: u32, plan: Option<PlanProgress>) -> TransferState {
        TransferState::Running {
            total,
            done: 0,
            from_name: self.from_name.clone(),
            to_name: self.to_name.clone(),
            plan,
        }
    }
}

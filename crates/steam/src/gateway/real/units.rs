//! Reading storage units from the GC.

use std::sync::Arc;

use oi_core::storage::config::storage_limits::{CONTENTS_POLL, CONTENTS_SETTLE};
use oi_core::storage::gc_config::item_def;
use tokio::task::yield_now;
use tokio::time::Instant;

use super::super::config::message;
use super::super::snapshot_store::UnitMeta;
use super::context::Items;
use super::events::Lost;
use super::task::GcTask;
use crate::gateway::UserFacingError;
use crate::gc::CasketError;
use crate::{GcItem, ItemId};

const NAME_ID_DIGITS: usize = 4;

#[derive(Debug, thiserror::Error)]
pub(super) enum LoadError {
    #[error(transparent)]
    Casket(#[from] CasketError),
    #[error("{}", .0.0)]
    Lost(Lost),
}

impl From<Lost> for LoadError {
    fn from(lost: Lost) -> Self {
        Self::Lost(lost)
    }
}

/// "Storage Unit 0178" for a unit nobody has named.
fn default_name(id: ItemId) -> String {
    let id = id.to_string();
    let end = id.get(id.len().saturating_sub(NAME_ID_DIGITS)..);
    format!("Storage Unit {}", end.unwrap_or(&id))
}

pub(super) fn storage_units(inventory: &[Arc<GcItem>]) -> Vec<UnitMeta> {
    let units = inventory
        .iter()
        .filter(|item| item.def_index == item_def::STORAGE_UNIT);
    units
        .map(|item| UnitMeta {
            id: item.id,
            name: item
                .custom_name
                .clone()
                .unwrap_or_else(|| default_name(item.id)),
            item_count: item.casket_contained_item_count.unwrap_or(0),
        })
        .collect()
}

impl GcTask {
    /// Reads the units from the inventory the GC has just sent, then the contents of each.
    pub(super) async fn sync(&mut self, force: bool) -> Result<(), UserFacingError> {
        let units = storage_units(&self.live.client.inventory());
        let keep: Vec<String> = units.iter().map(|unit| unit.id.to_string()).collect();
        let context = Arc::clone(&self.context);
        context
            .query(move |store, steam_id| {
                let keep: Vec<&str> = keep.iter().map(String::as_str).collect();
                store.prune_units(steam_id, &keep)
            })
            .await;
        context.snapshot.set_units(units);
        if !self.live.is_synced() {
            context.restore_units().await;
            if self.events.is_closed() {
                return Err(UserFacingError::conflict(message::DISCONNECTED));
            }
            context.mark_ready(&self.live);
        }
        context.snapshot.set_loading_units(true);
        self.load_units(force).await;
        context.snapshot.set_loading_units(false);
        Ok(())
    }

    async fn load_units(&mut self, force: bool) {
        for unit in self.context.snapshot.units() {
            if !force && self.context.has_contents(unit.id, unit.item_count) {
                continue;
            }
            match self.load_unit(&unit).await {
                Ok(_) => {}
                Err(LoadError::Lost(_)) => return,
                Err(LoadError::Casket(error)) => {
                    tracing::warn!(unit = %unit.name, %error, "could not load a storage unit");
                }
            }
        }
    }

    /// Reads a unit's contents from the GC; `None` when there is no session to read them with.
    async fn load_unit(&mut self, unit: &UnitMeta) -> Result<Option<Items>, LoadError> {
        if self.events.lost().is_some() || !self.live.has_session() {
            return Ok(None);
        }
        let items: Items = if unit.item_count > 0 {
            drop(self.load_contents(unit).await?);
            self.load_contents(unit).await?.into()
        } else {
            Vec::new().into()
        };
        self.context
            .keep_unit(unit.id, unit.item_count, Arc::clone(&items))
            .await;
        Ok(Some(items))
    }

    async fn load_contents(&mut self, unit: &UnitMeta) -> Result<Vec<Arc<GcItem>>, LoadError> {
        let client = &self.live.client;
        tokio::select! {
            loaded = client.load_casket(unit.id) => loaded?,
            lost = self.events.until_lost() => return Err(lost.into()),
        };
        // The GC's "contents loaded" notice can precede the item records, so wait for the full
        // count.
        let deadline = Instant::now() + CONTENTS_SETTLE;
        loop {
            // Lets the actor act on the events up to here first. It shows the count Steam sent
            // with them, which must not land on top of the one we are about to set.
            yield_now().await;
            let mut items = self.live.client.inventory();
            items.retain(|item| item.casket_id == Some(unit.id));
            if items.len() >= unit.item_count as usize || Instant::now() >= deadline {
                return Ok(items);
            }
            self.events.pause(CONTENTS_POLL).await?;
        }
    }

    /// Re-reads a unit after a move, expecting an exact count so we don't wait on a stale
    /// attribute.
    pub(super) async fn reload_after_move(
        &mut self,
        unit: ItemId,
        expected: u32,
    ) -> Result<(), LoadError> {
        let Some(meta) = self.context.snapshot.unit(unit) else {
            return Ok(());
        };
        self.context.snapshot.set_unit_count(unit, expected);
        let expecting = UnitMeta {
            item_count: expected,
            ..meta
        };
        // A skipped reload leaves the pre-move contents cached, so only a real read may replace
        // the count.
        if let Some(items) = self.load_unit(&expecting).await? {
            let count = u32::try_from(items.len()).unwrap_or(u32::MAX);
            self.context.snapshot.set_unit_count(unit, count);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unnamed_units_go_by_the_end_of_their_id() {
        assert_eq!(default_name(ItemId(30_355_550_178)), "Storage Unit 0178");
        assert_eq!(default_name(ItemId(7)), "Storage Unit 7");
    }
}

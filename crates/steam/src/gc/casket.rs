//! Storage units. The GC and its messages call them caskets.

use std::sync::Arc;

use steam_vent_proto_common::protobuf::{Enum, Message};
use steam_vent_proto_csgo::econ_gcmessages::{CMsgCasketItem, EGCItemMsg};
use tokio::time::timeout;

use super::config::{CASKET_LOAD_TIMEOUT, NOTIFICATION_CASKET_CONTENTS};
use super::{GcEvent, GcItem, ItemId};
use crate::client::{SteamClient, SteamError, SteamEvent};

#[derive(Debug, Clone, thiserror::Error)]
pub enum CasketError {
    #[error("No casket matching ID {0} was found")]
    NotFound(ItemId),
    #[error("Loading casket contents timed out")]
    TimedOut,
    #[error(transparent)]
    Steam(#[from] SteamError),
}

impl SteamClient {
    /// Asks the GC to move an item into a storage unit. The answer is a
    /// [`GcEvent::Customization`] whose first id is the unit.
    pub fn add_to_casket(&self, casket: ItemId, item: ItemId) -> Result<(), SteamError> {
        self.send_casket(EGCItemMsg::k_EMsgGCCasketItemAdd, casket, item)
    }

    /// Asks the GC to move an item out of a storage unit. Answered like
    /// [`add_to_casket`](Self::add_to_casket).
    pub fn remove_from_casket(&self, casket: ItemId, item: ItemId) -> Result<(), SteamError> {
        self.send_casket(EGCItemMsg::k_EMsgGCCasketItemExtract, casket, item)
    }

    fn send_casket(
        &self,
        kind: EGCItemMsg,
        casket: ItemId,
        item: ItemId,
    ) -> Result<(), SteamError> {
        let message = CMsgCasketItem {
            casket_item_id: Some(casket.0),
            item_item_id: Some(item.0),
            ..Default::default()
        };
        let body = message
            .write_to_bytes()
            .map_err(|_| SteamError::Unencodable)?;
        self.send_gc(kind.value().cast_unsigned(), body)
    }

    /// The items in a storage unit, loaded from the GC unless the inventory has them all already.
    ///
    /// The GC's "contents loaded" notice can arrive before the last items, so compare the result
    /// with the unit's count and read [`inventory`](Self::inventory) again if some are missing.
    /// Load one unit at a time: the GC drops a unit's items when another loads.
    pub async fn load_casket(&self, casket: ItemId) -> Result<Vec<Arc<GcItem>>, CasketError> {
        let mut events = self.subscribe();
        let inventory = self.inventory();
        let unit = inventory
            .iter()
            .find(|item| item.id == casket)
            .ok_or(CasketError::NotFound(casket))?;
        let count = unit.casket_contained_item_count.unwrap_or(0);
        if count == 0 {
            return Ok(Vec::new());
        }
        let loaded = contents(inventory, casket);
        if loaded.len() == count as usize {
            return Ok(loaded);
        }
        self.send_casket(EGCItemMsg::k_EMsgGCCasketItemLoadContents, casket, casket)?;
        let notice = async {
            while let Some(event) = events.recv().await {
                match event {
                    SteamEvent::Gc(GcEvent::Customization { item_ids, kind })
                        if kind == NOTIFICATION_CASKET_CONTENTS
                            && item_ids.first() == Some(&casket) =>
                    {
                        return Ok(());
                    }
                    SteamEvent::Disconnected { .. } | SteamEvent::Ended(_) => break,
                    _ => {}
                }
            }
            Err(CasketError::Steam(SteamError::NotLoggedOn))
        };
        timeout(CASKET_LOAD_TIMEOUT, notice)
            .await
            .map_err(|_| CasketError::TimedOut)??;
        Ok(contents(self.inventory(), casket))
    }
}

fn contents(inventory: Vec<Arc<GcItem>>, casket: ItemId) -> Vec<Arc<GcItem>> {
    inventory
        .into_iter()
        .filter(|item| item.casket_id == Some(casket))
        .collect()
}

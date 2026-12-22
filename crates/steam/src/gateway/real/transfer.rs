use oi_core::storage::config::storage_limits::{MOVE_CONFIRM_TIMEOUT, MOVE_GAP};
use oi_core::storage::gc_config::casket_notification;
use oi_core::storage::types::TransferFailure;

use super::super::config::message;
use super::events::{Lost, TaskEvents, Unanswered};
use super::prepare::Place;
use crate::{GcEvent, ItemId, SteamClient, SteamError};

/// The slice of [`SteamClient`] a transfer needs; small enough to fake in tests.
pub(super) trait CasketGc: Sync {
    fn add_to_casket(&self, casket: ItemId, item: ItemId) -> Result<(), SteamError>;
    fn remove_from_casket(&self, casket: ItemId, item: ItemId) -> Result<(), SteamError>;
}

impl CasketGc for SteamClient {
    fn add_to_casket(&self, casket: ItemId, item: ItemId) -> Result<(), SteamError> {
        self.add_to_casket(casket, item)
    }

    fn remove_from_casket(&self, casket: ItemId, item: ItemId) -> Result<(), SteamError> {
        self.remove_from_casket(casket, item)
    }
}

pub(super) struct TransferJob<'a, G> {
    pub gc: &'a G,
    pub from: Place,
    pub to: Place,
    pub item_ids: &'a [ItemId],
    pub name_of: &'a (dyn Fn(ItemId) -> String + Sync),
    pub on_progress: &'a (dyn Fn(u32) + Sync),
    pub is_cancelled: &'a (dyn Fn() -> bool + Sync),
}

#[derive(Debug, Default, PartialEq)]
pub(super) struct TransferOutcome {
    pub done: u32,
    /// Confirmed unit changes, including a first hop whose second hop failed.
    pub removed_from_unit: u32,
    pub added_to_unit: u32,
    pub failures: Vec<TransferFailure>,
    pub cancelled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
enum MoveError {
    #[error("{0}")]
    Full(&'static str),
    /// The item may or may not have moved.
    #[error("{}", message::MOVE_UNCONFIRMED)]
    Unconfirmed,
    #[error("{}", message::NOT_CONNECTED)]
    NotSent,
}

impl From<Unanswered> for MoveError {
    fn from(unanswered: Unanswered) -> Self {
        match unanswered {
            Unanswered::NotSent => Self::NotSent,
            Unanswered::TimedOut | Unanswered::Lost => Self::Unconfirmed,
        }
    }
}

/// Asks for one hop and waits until the GC confirms or refuses an action on that unit.
async fn hop(
    events: &mut TaskEvents,
    unit: ItemId,
    done: u32,
    full: (u32, &'static str),
    send: impl FnOnce() -> Result<(), SteamError>,
) -> Result<(), MoveError> {
    let answer = events.ask(MOVE_CONFIRM_TIMEOUT, send, |event| match event {
        GcEvent::Customization { item_ids, kind }
            if item_ids.first() == Some(&unit) && [done, full.0].contains(kind) =>
        {
            Some(*kind)
        }
        _ => None,
    });
    if answer.await? == full.0 {
        return Err(MoveError::Full(full.1));
    }
    Ok(())
}

impl<G: CasketGc> TransferJob<'_, G> {
    /// Moves one item. `held` says whether it is in the inventory on its way to a unit.
    async fn move_item(
        &self,
        events: &mut TaskEvents,
        item: ItemId,
        outcome: &mut TransferOutcome,
        held: &mut bool,
    ) -> Result<(), MoveError> {
        if let Place::Unit(unit) = self.from {
            let full = (casket_notification::INVENTORY_FULL, message::INVENTORY_FULL);
            hop(events, unit, casket_notification::REMOVED, full, || {
                self.gc.remove_from_casket(unit, item)
            })
            .await?;
            outcome.removed_from_unit += 1;
            *held = true;
        }
        if let Place::Unit(unit) = self.to {
            let full = (casket_notification::TOO_FULL, message::UNIT_FULL);
            hop(events, unit, casket_notification::ADDED, full, || {
                self.gc.add_to_casket(unit, item)
            })
            .await?;
            outcome.added_to_unit += 1;
        }
        outcome.done += 1;
        Ok(())
    }

    /// Moves items one at a time, waiting for the GC to confirm each hop. Unit to unit goes
    /// through the inventory, so a failure on the second hop is reported as "left in your
    /// inventory". An item whose move was not confirmed is reported and never tried again.
    pub(super) async fn run(&self, events: &mut TaskEvents) -> TransferOutcome {
        let mut outcome = TransferOutcome::default();
        for &item in self.item_ids {
            if (self.is_cancelled)() {
                outcome.cancelled = true;
                break;
            }
            let mut held = false;
            let mut moved = self.move_item(events, item, &mut outcome, &mut held).await;
            if moved == Err(MoveError::Unconfirmed) {
                moved = self.move_item(events, item, &mut outcome, &mut held).await;
            }
            if let Err(error) = moved {
                outcome.failures.push(TransferFailure {
                    item_id: item.to_string(),
                    name: (self.name_of)(item),
                    reason: if held {
                        format!("{error}; the item was left in your inventory")
                    } else {
                        error.to_string()
                    },
                });
                // A full inventory/unit will fail every remaining item the same way, and so will
                // a lost session.
                if matches!(error, MoveError::Full(_) | MoveError::NotSent)
                    || events.lost().is_some()
                {
                    break;
                }
            }
            (self.on_progress)(outcome.done);
            // Losing the session here shows when the next item can't be sent.
            let _: Result<(), Lost> = events.pause(MOVE_GAP).await;
        }
        outcome
    }
}

#[cfg(test)]
mod tests;

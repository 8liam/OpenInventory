//! Renaming units, and Terminals. Nothing here may be sent twice; see [`TaskEvents::ask`].
//!
//! [`TaskEvents::ask`]: super::events::TaskEvents::ask

use std::cmp::Reverse;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::Duration;

use oi_core::storage::config::storage_limits::{
    ACTIVATE_CONFIRM_TIMEOUT, OFFER_TIMEOUT, RENAME_CONFIRM_TIMEOUT,
};
use oi_core::storage::gc_config::{
    FINAL_OFFER_POINTS, UNLOCK_CRATE_NOTIFICATION, casket_notification, gc_attribute, gc_message,
};

use super::super::config::message;
use super::events::Unanswered;
use super::task::{GcTask, TaskResult};
use crate::gateway::UserFacingError;
use crate::rename::encode_name_item;
use crate::terminal::{encode_load_terminal_offer, encode_open_crate, encode_request_offer};
use crate::{GcEvent, GcItem, ItemId};

impl GcTask {
    /// Sends one message and turns silence into `unconfirmed`.
    async fn request(
        &mut self,
        kind: u32,
        body: Vec<u8>,
        limit: Duration,
        unconfirmed: &str,
        confirms: impl Fn(&GcEvent) -> bool,
    ) -> Result<(), UserFacingError> {
        let client = &self.live.client;
        self.events
            .ask(
                limit,
                || client.send_gc(kind, body),
                |event| confirms(event).then_some(()),
            )
            .await
            .map_err(|unanswered| match unanswered {
                Unanswered::NotSent => UserFacingError::not_connected(),
                Unanswered::TimedOut | Unanswered::Lost => UserFacingError::conflict(unconfirmed),
            })
    }

    pub(super) async fn rename(&mut self, unit: ItemId, name: &str) -> Result<(), UserFacingError> {
        self.rename_once(unit, name).await?;
        self.rename_once(unit, name).await
    }

    async fn rename_once(&mut self, unit: ItemId, name: &str) -> Result<(), UserFacingError> {
        self.request(
            gc_message::NAME_ITEM,
            encode_name_item(unit, name),
            RENAME_CONFIRM_TIMEOUT,
            message::RENAME_UNCONFIRMED,
            |event| {
                matches!(event, GcEvent::ItemChanged { new, .. }
                    if new.id == unit && new.custom_name.as_deref() == Some(name))
            },
        )
        .await
    }

    /// The Terminal as the GC last described it, if you hold it.
    fn terminal(&self, id: ItemId) -> Result<Arc<GcItem>, UserFacingError> {
        let mut inventory = self.context.loose_inventory().into_iter();
        inventory
            .find(|item| item.id == id)
            .ok_or_else(|| UserFacingError::not_found(message::TERMINAL_NOT_FOUND))
    }

    pub(super) async fn activate(&mut self, terminal: ItemId) -> Result<(), UserFacingError> {
        // Asked twice at once, the second would open a Terminal that is already running.
        if expires(&*self.terminal(terminal)?) {
            return Err(UserFacingError::conflict(message::TERMINAL_ALREADY_ACTIVE));
        }
        // The notice lists items "to which something happened". Nothing says which ones those are
        // after an unlock, so one without this Terminal can still be about it. One about something
        // else we already held is not: it is the late answer to an earlier activation.
        let inventory = self.live.client.inventory().into_iter();
        let others: HashSet<_> = inventory
            .map(|item| item.id)
            .filter(|id| *id != terminal)
            .collect();
        let is_about_it =
            |ids: &[ItemId]| ids.contains(&terminal) || !ids.iter().any(|id| others.contains(id));
        self.request(
            gc_message::OPEN_CRATE,
            encode_open_crate(terminal),
            ACTIVATE_CONFIRM_TIMEOUT,
            message::ACTIVATION_UNCONFIRMED,
            |event| match event {
                GcEvent::Customization { kind, item_ids } => {
                    *kind == UNLOCK_CRATE_NOTIFICATION && is_about_it(item_ids)
                }
                GcEvent::ItemChanged { new, .. } => new.id == terminal && expires(new),
                _ => false,
            },
        )
        .await
    }

    /// What an active Terminal currently offers, newest first (older offers can linger in the
    /// inventory).
    fn offered_by(&self, terminal: ItemId) -> Vec<Arc<GcItem>> {
        let mut offered = self.live.client.inventory();
        offered.retain(|item| item.casket_id == Some(terminal));
        offered.sort_by_key(|item| Reverse(item.id));
        offered
    }

    /// The Terminal's points counter; `None` until its first offer exists.
    fn points(&self, terminal: ItemId) -> Result<Option<u32>, UserFacingError> {
        let terminal = self.terminal(terminal)?;
        Ok(terminal.attribute_u32(gc_attribute::QUEST_POINTS_REMAINING))
    }

    /// Sends one offer message and returns the Terminal's offered items once the GC reports them.
    async fn request_offer(&mut self, terminal: ItemId, kind: u32, body: Vec<u8>) -> TaskResult {
        self.request(
            kind,
            body,
            OFFER_TIMEOUT,
            message::OFFER_UNCONFIRMED,
            |event| {
                matches!(event, GcEvent::Customization { item_ids, kind }
                    if item_ids.first() == Some(&terminal) && *kind == casket_notification::CONTENTS)
            },
        )
        .await?;
        Ok(self.offered_by(terminal))
    }

    /// Terminal state is read inside the session, from the inventory the GC has just sent.
    pub(super) async fn current_offer(&mut self, terminal: ItemId) -> TaskResult {
        let points = self.points(terminal)?;
        let existing = self.offered_by(terminal);
        if !existing.is_empty() {
            return Ok(existing);
        }
        // No points yet means the first offer was never generated; otherwise just load it.
        let Some(points) = points else {
            return self.move_on(terminal, 0).await;
        };
        let body = encode_load_terminal_offer(terminal, points);
        self.request_offer(terminal, gc_message::LOAD_TERMINAL_OFFER, body)
            .await
    }

    /// Asks for the offer after the one that goes with `points`. After a request nobody answered it
    /// refuses: that one may still go through, and a second would skip an offer nobody has seen.
    async fn move_on(&mut self, terminal: ItemId, points: u32) -> TaskResult {
        if !self.live.begin_offer(terminal) {
            return Err(UserFacingError::conflict(message::OFFER_PENDING));
        }
        let body = encode_request_offer(terminal, points);
        self.request_offer(terminal, gc_message::OPEN_CRATE, body)
            .await
    }

    /// The points of a Terminal that has an offer, and another one after it.
    fn points_to_move_on(&self, terminal: ItemId) -> Result<u32, UserFacingError> {
        let points = self
            .points(terminal)?
            .ok_or_else(|| UserFacingError::conflict(message::NO_OFFER))?;
        if points == FINAL_OFFER_POINTS {
            return Err(UserFacingError::conflict(message::FINAL_OFFER));
        }
        Ok(points)
    }

    /// Gives up the offer on the table, which has to be `seen` if that is given.
    pub(super) async fn next_offer(
        &mut self,
        terminal: ItemId,
        seen: Option<ItemId>,
    ) -> TaskResult {
        let mut points = self.points_to_move_on(terminal)?;
        if let Some(seen) = seen {
            // A new session does not know the offer before it is asked to load it.
            self.current_offer(terminal).await?;
            // The points first: were another offer to arrive between the two lines, the message
            // would still be about the one before, and this would notice.
            points = self.points_to_move_on(terminal)?;
            let offered = self.offered_by(terminal);
            if offered.first().is_none_or(|offer| offer.id != seen) {
                return Err(UserFacingError::conflict(message::OFFER_CHANGED));
            }
        }
        self.move_on(terminal, points).await
    }
}

/// Only an activated Terminal runs out.
fn expires(terminal: &GcItem) -> bool {
    terminal
        .attribute
        .iter()
        .any(|attribute| attribute.def_index == Some(gc_attribute::EXPIRATION_DATE))
}

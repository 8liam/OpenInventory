//! Renaming units, and Terminals. Nothing here may be sent twice; see [`TaskEvents::ask`].
//!
//! [`TaskEvents::ask`]: super::events::TaskEvents::ask

use std::cmp::Reverse;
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
        self.request(
            gc_message::OPEN_CRATE,
            encode_open_crate(terminal),
            ACTIVATE_CONFIRM_TIMEOUT,
            message::ACTIVATION_UNCONFIRMED,
            |event| match event {
                GcEvent::Customization { kind, .. } => *kind == UNLOCK_CRATE_NOTIFICATION,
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
        let (kind, body) = match points {
            None => (gc_message::OPEN_CRATE, encode_request_offer(terminal, 0)),
            Some(points) => (
                gc_message::LOAD_TERMINAL_OFFER,
                encode_load_terminal_offer(terminal, points),
            ),
        };
        self.request_offer(terminal, kind, body).await
    }

    pub(super) async fn next_offer(&mut self, terminal: ItemId) -> TaskResult {
        let points = self
            .points(terminal)?
            .ok_or_else(|| UserFacingError::conflict(message::NO_OFFER))?;
        if points == FINAL_OFFER_POINTS {
            return Err(UserFacingError::conflict(message::FINAL_OFFER));
        }
        let body = encode_request_offer(terminal, points);
        self.request_offer(terminal, gc_message::OPEN_CRATE, body)
            .await
    }
}

/// Only an activated Terminal runs out.
fn expires(terminal: &GcItem) -> bool {
    terminal
        .attribute
        .iter()
        .any(|attribute| attribute.def_index == Some(gc_attribute::EXPIRATION_DATE))
}

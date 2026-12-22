//! The inventory, kept current from the shared objects (SO) the GC sends.

use std::sync::Arc;

use steam_vent_proto_common::protobuf::{self, Message};
use steam_vent_proto_csgo::gcsdk_gcmessages::{
    CMsgClientWelcome, CMsgSOMultipleObjects, CMsgSOSingleObject,
};

use super::config::SO_TYPE_ITEM;
use super::decode::{ItemError, decode_id, decode_item};
use super::{GcEvent, GcItem};

/// `None` until the first welcome. Kept between GC sessions, until the next welcome replaces it.
#[derive(Default)]
pub(crate) struct Inventory(Option<Vec<Arc<GcItem>>>);

/// The item, or `None` with a warning when the GC sent something we can't read.
fn readable<T>(decoded: Result<T, ItemError>) -> Option<T> {
    decoded
        .inspect_err(|error| tracing::warn!(%error, "skipped an inventory item"))
        .ok()
}

impl Inventory {
    pub(crate) fn items(&self) -> &[Arc<GcItem>] {
        self.0.as_deref().unwrap_or_default()
    }

    /// A welcome without an inventory means the one we have is still current.
    pub(super) fn on_welcome(&mut self, welcome: &CMsgClientWelcome) {
        let caches = welcome.outofdate_subscribed_caches.first();
        let items = caches.and_then(|cache| {
            cache
                .objects
                .iter()
                .rfind(|objects| objects.type_id() == SO_TYPE_ITEM)
        });
        if let Some(items) = items {
            let decoded = items
                .object_data
                .iter()
                .filter_map(|data| readable(decode_item(data)));
            self.0 = Some(decoded.map(Arc::new).collect());
        }
        self.0.get_or_insert_default();
    }

    pub(super) fn on_create(&mut self, body: &[u8]) -> protobuf::Result<Option<GcEvent>> {
        let object = CMsgSOSingleObject::parse_from_bytes(body)?;
        Ok(self.create(object.type_id(), object.object_data()))
    }

    pub(super) fn on_update(&mut self, body: &[u8]) -> protobuf::Result<Option<GcEvent>> {
        let object = CMsgSOSingleObject::parse_from_bytes(body)?;
        Ok(self.update(object.type_id(), object.object_data()))
    }

    pub(super) fn on_destroy(&mut self, body: &[u8]) -> protobuf::Result<Option<GcEvent>> {
        let object = CMsgSOSingleObject::parse_from_bytes(body)?;
        Ok(self.destroy(object.type_id(), object.object_data()))
    }

    /// CS2 only ever puts modified objects in this message; new and removed ones come alone.
    pub(super) fn on_update_multiple(&mut self, body: &[u8]) -> protobuf::Result<Vec<GcEvent>> {
        let objects = CMsgSOMultipleObjects::parse_from_bytes(body)?.objects_modified;
        Ok(objects
            .iter()
            .filter_map(|object| self.update(object.type_id(), object.object_data()))
            .collect())
    }

    fn items_of(&mut self, type_id: i32) -> Option<&mut Vec<Arc<GcItem>>> {
        self.0.as_mut().filter(|_| type_id == SO_TYPE_ITEM)
    }

    fn create(&mut self, type_id: i32, data: &[u8]) -> Option<GcEvent> {
        let items = self.items_of(type_id)?;
        let item = Arc::new(readable(decode_item(data))?);
        items.push(Arc::clone(&item));
        Some(GcEvent::ItemAcquired(item))
    }

    fn update(&mut self, type_id: i32, data: &[u8]) -> Option<GcEvent> {
        let items = self.items_of(type_id)?;
        let new = Arc::new(readable(decode_item(data))?);
        let slot = items.iter_mut().find(|item| item.id == new.id)?;
        let old = std::mem::replace(slot, Arc::clone(&new));
        Some(GcEvent::ItemChanged { old, new })
    }

    fn destroy(&mut self, type_id: i32, data: &[u8]) -> Option<GcEvent> {
        let items = self.items_of(type_id)?;
        let id = readable(decode_id(data))?;
        let index = items.iter().position(|item| item.id == id)?;
        Some(GcEvent::ItemRemoved(items.remove(index)))
    }
}

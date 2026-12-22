//! The CS2 Game Coordinator (GC): the session, the inventory it sends and storage unit actions.

mod casket;
mod config;
mod decode;
mod inventory;
mod item;
mod item_json;
mod session;

use std::sync::Arc;

pub use casket::CasketError;
pub(crate) use config::CS2_APP_ID;
pub(crate) use inventory::Inventory;
pub use item::{GcAttribute, GcEquipped, GcItem, GcSticker, GcTime, ItemId, ValueBytes};
pub(crate) use session::{GcSession, hello_message};

/// Why the GC says we have no session, from CMsgConnectionStatus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GcConnectionStatus {
    GoingDown,
    NoSession,
    InLogonQueue,
    NoSteam,
    Other(i32),
}

#[derive(Debug, Clone)]
pub enum GcEvent {
    /// The GC session is open and [`SteamClient::inventory`](crate::SteamClient::inventory) is
    /// what the GC just sent.
    Connected,
    /// The GC session ended without us asking. The client keeps saying hello while it is playing.
    Disconnected(GcConnectionStatus),
    /// The GC refuses this account or region for good.
    FatalError {
        code: u32,
        message: String,
    },
    ItemAcquired(Arc<GcItem>),
    ItemChanged {
        old: Arc<GcItem>,
        new: Arc<GcItem>,
    },
    ItemRemoved(Arc<GcItem>),
    /// The GC finished something we asked for. `kind` is an EGCItemCustomizationNotification.
    Customization {
        item_ids: Vec<ItemId>,
        kind: u32,
    },
    /// Every message from the GC as it arrived, before the event it causes, if any.
    Message {
        kind: u32,
        body: Arc<[u8]>,
    },
}

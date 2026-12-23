//! Opening and keeping a GC session: we say hello until the GC welcomes us.

use std::sync::Arc;
use std::time::Duration;

use steam_vent_proto_common::protobuf::{self, Enum, Message};
use steam_vent_proto_csgo::cstrike15_gcmessages::{
    CMsgGCCStrike15_v2_ClientLogonFatalError, ECsgoGCMsg,
};
use steam_vent_proto_csgo::econ_gcmessages::{CMsgGCItemCustomizationNotification, EGCItemMsg};
use steam_vent_proto_csgo::gcsdk_gcmessages::{
    CMsgClientHello, CMsgClientWelcome, CMsgConnectionStatus, GCConnectionStatus,
};
use steam_vent_proto_csgo::gcsystemmsgs::{EGCBaseClientMsg, ESOMsg};
use tokio::time::Instant;

use super::config::{HELLO_RETRY_MAX, HELLO_RETRY_MIN, HELLO_START, HELLO_VERSION};
use super::{GcConnectionStatus, GcEvent, ItemId};
use crate::client::Shared;

/// The GC messages we act on.
enum Incoming {
    Welcome,
    ConnectionStatus,
    FatalError,
    Customization,
    ItemCreated,
    ItemUpdated,
    ItemsUpdated,
    ItemDestroyed,
}

impl Incoming {
    /// Each enum numbers a range of its own.
    fn from_kind(kind: u32) -> Option<Self> {
        let kind = kind.cast_signed();
        if let Some(kind) = ESOMsg::from_i32(kind) {
            return match kind {
                ESOMsg::k_ESOMsg_Create => Some(Self::ItemCreated),
                ESOMsg::k_ESOMsg_Update => Some(Self::ItemUpdated),
                ESOMsg::k_ESOMsg_UpdateMultiple => Some(Self::ItemsUpdated),
                ESOMsg::k_ESOMsg_Destroy => Some(Self::ItemDestroyed),
                _ => None,
            };
        }
        if let Some(kind) = EGCBaseClientMsg::from_i32(kind) {
            return match kind {
                EGCBaseClientMsg::k_EMsgGCClientWelcome => Some(Self::Welcome),
                EGCBaseClientMsg::k_EMsgGCClientConnectionStatus => Some(Self::ConnectionStatus),
                _ => None,
            };
        }
        if kind == ECsgoGCMsg::k_EMsgGCCStrike15_v2_ClientLogonFatalError.value() {
            return Some(Self::FatalError);
        }
        (kind == EGCItemMsg::k_EMsgGCItemCustomizationNotification.value())
            .then_some(Self::Customization)
    }
}

/// When to say hello next, and how long to wait after that.
#[derive(Clone, Copy)]
struct Hello {
    at: Instant,
    retry: Duration,
}

/// The GC side of a logged-on client. Whether we are connected lives in [`Shared`].
pub(crate) struct GcSession {
    shared: Arc<Shared>,
    playing: bool,
    hello: Option<Hello>,
}

pub(crate) fn hello_message() -> CMsgClientHello {
    CMsgClientHello {
        version: Some(HELLO_VERSION),
        client_session_need: Some(0),
        client_launcher: Some(0),
        steam_launcher: Some(0),
        ..Default::default()
    }
}

/// `None` when the GC says we have a session. A message without a status means we don't.
fn lost_status(message: &CMsgConnectionStatus) -> Option<GcConnectionStatus> {
    let status = message.status.map(|status| status.enum_value());
    Some(match status {
        Some(Ok(GCConnectionStatus::GCConnectionStatus_HAVE_SESSION)) => return None,
        Some(Ok(GCConnectionStatus::GCConnectionStatus_GC_GOING_DOWN)) => {
            GcConnectionStatus::GoingDown
        }
        Some(Ok(GCConnectionStatus::GCConnectionStatus_NO_SESSION)) | None => {
            GcConnectionStatus::NoSession
        }
        Some(Ok(GCConnectionStatus::GCConnectionStatus_NO_SESSION_IN_LOGON_QUEUE)) => {
            GcConnectionStatus::InLogonQueue
        }
        Some(Ok(GCConnectionStatus::GCConnectionStatus_NO_STEAM)) => GcConnectionStatus::NoSteam,
        Some(Err(code)) => GcConnectionStatus::Other(code),
    })
}

fn customization(notice: CMsgGCItemCustomizationNotification) -> Option<GcEvent> {
    let kind = notice.request();
    (!notice.item_id.is_empty() && kind != 0).then(|| GcEvent::Customization {
        kind,
        item_ids: notice.item_id.into_iter().map(ItemId).collect(),
    })
}

impl GcSession {
    pub(crate) fn new(shared: Arc<Shared>) -> Self {
        Self {
            shared,
            playing: false,
            hello: None,
        }
    }

    /// Steam only routes GC messages while we claim to play the game, so that opens and closes
    /// the session. Asking again without a session starts the hellos over.
    pub(crate) fn set_playing(&mut self, playing: bool) {
        self.playing = playing;
        if !playing {
            self.shared.status().gc_connected = false;
            self.hello = None;
        } else if !self.shared.status().gc_connected {
            self.restart_hello();
        }
    }

    fn restart_hello(&mut self) {
        self.hello = Some(Hello {
            at: Instant::now() + HELLO_START,
            retry: HELLO_RETRY_MIN,
        });
    }

    pub(crate) fn next_hello(&self) -> Option<Instant> {
        self.hello.map(|hello| hello.at)
    }

    pub(crate) fn on_hello_sent(&mut self) {
        if let Some(hello) = &mut self.hello {
            hello.at = Instant::now() + hello.retry;
            hello.retry = (hello.retry * 2).min(HELLO_RETRY_MAX);
        }
    }

    /// The Steam connection is gone, and the GC session with it.
    pub(crate) fn on_steam_lost(&mut self) {
        let was_connected = self.shared.status().gc_connected;
        self.set_playing(false);
        if was_connected {
            self.emit(GcEvent::Disconnected(GcConnectionStatus::NoSession));
        }
    }

    fn emit(&self, event: GcEvent) {
        self.shared.emit(crate::SteamEvent::Gc(event));
    }

    pub(crate) fn receive(&mut self, kind: u32, body: &[u8]) {
        self.emit(GcEvent::Message {
            kind,
            body: body.into(),
        });
        if let Err(error) = self.handle(kind, body) {
            tracing::warn!(kind, %error, "skipped a GC message");
        }
    }

    fn handle(&mut self, kind: u32, body: &[u8]) -> protobuf::Result<()> {
        let Some(incoming) = Incoming::from_kind(kind) else {
            return Ok(());
        };
        // The inventory changes before anyone hears about it, and is unlocked again by then.
        let events = match incoming {
            Incoming::Welcome => {
                self.on_welcome(&CMsgClientWelcome::parse_from_bytes(body)?);
                Vec::new()
            }
            Incoming::ConnectionStatus => {
                self.on_status(&CMsgConnectionStatus::parse_from_bytes(body)?);
                Vec::new()
            }
            Incoming::FatalError => {
                let error = CMsgGCCStrike15_v2_ClientLogonFatalError::parse_from_bytes(body)?;
                self.hello = None;
                vec![GcEvent::FatalError {
                    code: error.errorcode(),
                    message: error.message().to_owned(),
                }]
            }
            Incoming::Customization => {
                customization(CMsgGCItemCustomizationNotification::parse_from_bytes(body)?)
                    .into_iter()
                    .collect()
            }
            Incoming::ItemCreated => self
                .shared
                .status()
                .inventory
                .on_create(body)?
                .into_iter()
                .collect(),
            Incoming::ItemUpdated => self
                .shared
                .status()
                .inventory
                .on_update(body)?
                .into_iter()
                .collect(),
            Incoming::ItemDestroyed => self
                .shared
                .status()
                .inventory
                .on_destroy(body)?
                .into_iter()
                .collect(),
            Incoming::ItemsUpdated => self.shared.status().inventory.on_update_multiple(body)?,
        };
        events.into_iter().for_each(|event| self.emit(event));
        Ok(())
    }

    fn on_welcome(&mut self, welcome: &CMsgClientWelcome) {
        // A welcome that was still on its way when we stopped playing opens nothing.
        if !self.playing {
            return;
        }
        self.hello = None;
        {
            let mut status = self.shared.status();
            status.inventory.on_welcome(welcome);
            status.gc_connected = true;
        }
        self.emit(GcEvent::Connected);
    }

    fn on_status(&mut self, message: &CMsgConnectionStatus) {
        let Some(lost) = lost_status(message) else {
            return;
        };
        if !std::mem::take(&mut self.shared.status().gc_connected) {
            return;
        }
        self.restart_hello();
        self.emit(GcEvent::Disconnected(lost));
    }
}

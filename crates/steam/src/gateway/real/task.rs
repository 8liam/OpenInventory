use std::sync::Arc;

use oi_core::storage::config::storage_limits::GC_CONNECT_TIMEOUT;
use tokio::time::timeout;

use super::super::config::message;
use super::context::{Context, Live};
use super::events::TaskEvents;
use super::moves::Moves;
use crate::gateway::UserFacingError;
use crate::{GcEvent, GcItem, ItemId, SteamEvent};

/// Something that needs a CS2 session. An account runs one at a time: the GC drops a unit's items
/// when another loads, and moves answer without saying which item they were about.
#[derive(Debug, PartialEq)]
pub(super) enum Task {
    Sync {
        force: bool,
    },
    Rename {
        unit: ItemId,
        name: String,
    },
    Activate(ItemId),
    Offer(ItemId),
    NextOffer {
        terminal: ItemId,
        /// The offer to give up, if whoever asks says which.
        seen: Option<ItemId>,
    },
    Move(Box<Moves>),
}

/// The offered items of a Terminal, and nothing for the other tasks.
pub(super) type TaskResult = Result<Vec<Arc<GcItem>>, UserFacingError>;

impl Task {
    /// Whether whoever asks for `other` now can have the result of this one, which is waiting or
    /// `running`. Two clients that both ask for a Terminal's next offer are looking at the same
    /// offer, so they get one step between them, not two.
    pub(super) fn answers(&self, other: &Self, running: bool) -> bool {
        match (self, other) {
            // One that is running may have read the inventory before the change that prompted
            // the second request.
            (Self::Sync { force }, Self::Sync { force: wanted }) => !running && (*force || !wanted),
            (Self::Move(_), _) => false,
            _ => self == other,
        }
    }

    /// Whether it leaves units unread when it loses its session.
    pub(super) fn reads_units(&self) -> bool {
        matches!(self, Self::Sync { .. } | Self::Move(_))
    }

    /// Tidies up after a task that never got a session.
    pub(super) fn refuse(&self, context: &Context, error: &UserFacingError) {
        if let Self::Move(moves) = self {
            context.snapshot.set_transfer(moves.failed(&error.message));
        }
    }
}

/// A task with an open GC session.
pub(super) struct GcTask {
    pub context: Arc<Context>,
    pub live: Arc<Live>,
    pub events: TaskEvents,
}

/// Opens a session, or uses the one still open, and runs the task in it. When the connection goes
/// away this ends within the work at hand, not after a timeout.
pub(super) async fn run(
    context: Arc<Context>,
    live: Arc<Live>,
    mut events: TaskEvents,
    task: Arc<Task>,
) -> TaskResult {
    if let Err(error) = open_session(&live, &mut events).await {
        context.snapshot.set_sync_error(Some(error.message.clone()));
        task.refuse(&context, &error);
        return Err(error);
    }
    context.snapshot.set_sync_error(None);
    let mut gc = GcTask {
        context,
        live,
        events,
    };
    match &*task {
        Task::Sync { force } => gc.sync(*force).await?,
        Task::Rename { unit, name } => gc.rename(*unit, name).await?,
        Task::Activate(terminal) => gc.activate(*terminal).await?,
        Task::Offer(terminal) => return gc.current_offer(*terminal).await,
        Task::NextOffer { terminal, seen } => return gc.next_offer(*terminal, *seen).await,
        Task::Move(moves) => gc.run_moves(moves).await,
    }
    Ok(Vec::new())
}

/// Claims "playing CS2" just long enough for the GC to answer. Never kicks another session.
async fn open_session(live: &Live, events: &mut TaskEvents) -> Result<(), UserFacingError> {
    if live.has_session() {
        return Ok(());
    }
    if live.client.is_playing_blocked() {
        return Err(UserFacingError::cs2_running());
    }
    // Does nothing while Steam is logging on again; `welcomed` asks once it has.
    live.play();
    let opened = timeout(GC_CONNECT_TIMEOUT, welcomed(live, events))
        .await
        .unwrap_or_else(|_| Err(UserFacingError::gc_timeout()));
    if opened.is_err() {
        live.release();
    }
    opened
}

async fn welcomed(live: &Live, events: &mut TaskEvents) -> Result<(), UserFacingError> {
    while let Some(event) = events.next_raw().await {
        match event {
            SteamEvent::Gc(GcEvent::Connected) => return Ok(()),
            SteamEvent::Gc(GcEvent::FatalError { code, message }) => {
                let reason = if message.is_empty() {
                    code.to_string()
                } else {
                    message
                };
                return Err(UserFacingError::conflict(format!(
                    "Logon Fatal Error: {reason}"
                )));
            }
            SteamEvent::PlayingState { blocked: true, .. } => {
                return Err(UserFacingError::cs2_running());
            }
            SteamEvent::LoggedOn => {
                live.play();
            }
            _ => {}
        }
    }
    Err(UserFacingError::conflict(message::DISCONNECTED))
}

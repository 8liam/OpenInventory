//! The one owner of an account's connection. Commands, Steam's events and finished tasks are
//! handled one after the other, so none of them can see another half done.

use std::sync::Arc;

use oi_core::organiser::types::PlanRequest;
use oi_core::storage::types::TransferRequest;
use tokio::sync::{mpsc, oneshot};
use tokio::time::{Instant, sleep_until};

use super::super::config::{message, status};
use super::connection::{Connection, Step};
use super::context::Context;
use super::moves::Moves;
use super::task::Task;
use crate::accounts::SavedSession;
use crate::gateway::UserFacingError;
use crate::{GcItem, SteamEvent, blocking};

pub(super) type Reply<T> = oneshot::Sender<Result<T, UserFacingError>>;

pub(super) enum Command {
    Connect,
    Reconnect(Reply<()>),
    Disconnect(Reply<()>),
    Logout(Reply<()>),
    Run(Task, Reply<Vec<Arc<GcItem>>>),
    Transfer(TransferRequest, Reply<()>),
    Plan(PlanRequest, Reply<()>),
}

/// Where the account is between "never used" and "signed out".
pub(super) enum Phase {
    /// Nothing touches Steam until the first `Connect`.
    Idle,
    /// Connects again at this time.
    Waiting(Instant),
    Online(Box<Connection>),
    /// Disconnected, or stopped by an error. Only `Reconnect` starts again.
    Stopped,
    /// The login is deleted. This gateway is done; signing in again makes a new one.
    SignedOut,
}

enum Wake {
    Command(Option<Command>),
    ReconnectDue,
    Connection(Step),
}

pub(super) struct Actor {
    pub(super) context: Arc<Context>,
    pub(super) session: SavedSession,
    pub(super) phase: Phase,
    pub(super) reconnect_attempts: u32,
    commands: mpsc::UnboundedReceiver<Command>,
}

impl Phase {
    async fn next(&mut self, context: &Arc<Context>) -> Wake {
        match self {
            Self::Waiting(until) => {
                sleep_until(*until).await;
                Wake::ReconnectDue
            }
            Self::Online(connection) => Wake::Connection(connection.next(context).await),
            Self::Idle | Self::Stopped | Self::SignedOut => std::future::pending().await,
        }
    }
}

fn answer<T>(reply: Reply<T>, result: Result<T, UserFacingError>) {
    // Whoever asked may have gone away; the command counts anyway.
    let _ = reply.send(result);
}

impl Actor {
    pub(super) fn new(
        context: Arc<Context>,
        session: SavedSession,
        commands: mpsc::UnboundedReceiver<Command>,
    ) -> Self {
        Self {
            context,
            session,
            phase: Phase::Idle,
            reconnect_attempts: 0,
            commands,
        }
    }

    pub(super) async fn run(mut self) {
        loop {
            let wake = tokio::select! {
                biased;
                command = self.commands.recv() => Wake::Command(command),
                wake = self.phase.next(&self.context) => wake,
            };
            match wake {
                Wake::Command(Some(command)) => self.execute(command).await,
                // Every handle is gone.
                Wake::Command(None) => return self.close_connection().await,
                Wake::ReconnectDue => self.connect(),
                Wake::Connection(step) => self.advance(step).await,
            }
        }
    }

    async fn execute(&mut self, command: Command) {
        match command {
            Command::Connect => {
                if matches!(self.phase, Phase::Idle) {
                    self.connect_after_cooldown().await;
                }
            }
            Command::Reconnect(reply) => answer(reply, self.reconnect().await),
            Command::Disconnect(reply) => {
                self.disconnect().await;
                answer(reply, Ok(()));
            }
            Command::Logout(reply) => {
                answer(reply, self.log_out().await);
            }
            Command::Run(task, reply) => match self.connection_for(&task) {
                Ok(connection) => connection.submit(task, Some(reply)),
                Err(error) => answer(reply, Err(error)),
            },
            Command::Transfer(request, reply) => {
                let started = self.start_moves(|context| Moves::transfer(context, &request));
                answer(reply, started);
            }
            Command::Plan(request, reply) => {
                let started = self.start_moves(|context| Moves::plan(context, request));
                answer(reply, started);
            }
        }
    }

    async fn advance(&mut self, step: Step) {
        match step {
            Step::Event(SteamEvent::Ended(reason)) => return self.on_ended(reason).await,
            Step::Event(SteamEvent::LoggedOn) => self.on_logged_on().await,
            Step::Event(SteamEvent::PersonaName(ref name)) => self.on_persona_name(name).await,
            _ => {}
        }
        let Phase::Online(connection) = &mut self.phase else {
            return;
        };
        match step {
            Step::Event(event) => connection.handle(&self.context, event),
            Step::Finished(result) => connection.finish(&self.context, result),
            Step::SyncDue => connection.start_own_sync(),
            Step::ReleaseDue => connection.release_gc(),
        }
    }

    /// The connection, if it has synced once. Every GC request needs that, apart from a sync.
    fn synced_connection(&mut self) -> Result<&mut Connection, UserFacingError> {
        match &mut self.phase {
            Phase::Online(connection) if connection.live().is_synced() => Ok(connection),
            _ => Err(UserFacingError::conflict(message::NO_GC)),
        }
    }

    fn connection_for(&mut self, task: &Task) -> Result<&mut Connection, UserFacingError> {
        if let Task::Sync { .. } = task {
            return match &mut self.phase {
                Phase::Online(connection) if connection.is_logged_on() => Ok(connection),
                _ => Err(UserFacingError::not_connected()),
            };
        }
        let context = Arc::clone(&self.context);
        let connection = self.synced_connection()?;
        if let Task::Rename { unit, .. } = task
            && context.snapshot.unit(*unit).is_none()
        {
            return Err(UserFacingError::not_found(message::UNIT_NOT_FOUND));
        }
        Ok(connection)
    }

    /// Accepts a transfer or a plan, one at a time per account.
    fn start_moves(
        &mut self,
        prepare: impl FnOnce(&Context) -> Result<Moves, UserFacingError>,
    ) -> Result<(), UserFacingError> {
        let context = Arc::clone(&self.context);
        let connection = self.synced_connection()?;
        if context.snapshot.is_transferring() {
            return Err(UserFacingError::conflict(message::TRANSFER_RUNNING));
        }
        let moves = prepare(&context)?;
        context.allow_transfer();
        context.snapshot.set_transfer(moves.started());
        connection.submit(Task::Move(Box::new(moves)), None);
        Ok(())
    }

    /// Explicit retry after an error (e.g. "logged in elsewhere"), using the saved login.
    async fn reconnect(&mut self) -> Result<(), UserFacingError> {
        let sign_in_again = || UserFacingError::conflict(message::SIGN_IN_AGAIN);
        match &self.phase {
            // Not even the saved login: it may belong to the gateway that replaced this one.
            Phase::SignedOut => return Err(sign_in_again()),
            // A login is on its way. Another one would only count towards Steam's limit.
            Phase::Online(connection) if !connection.is_logged_on() => return Ok(()),
            _ => {}
        }
        let file = self.context.session_file.clone();
        let saved = blocking::run(move || file.load())
            .await
            .map_err(UserFacingError::internal)?;
        let saved = saved.ok_or_else(sign_in_again)?;
        self.disconnect().await;
        self.session = saved;
        self.connect_after_cooldown().await;
        Ok(())
    }

    /// Drops the live connection but keeps the units, for a reconnect.
    pub(super) async fn close_connection(&mut self) {
        let phase = std::mem::replace(&mut self.phase, Phase::Stopped);
        if let Phase::Online(connection) = phase {
            connection.close(&self.context).await;
        }
    }

    pub(super) async fn forget_connection(&mut self) {
        self.close_connection().await;
        self.reconnect_attempts = 0;
        self.context.forget_contents();
    }

    async fn disconnect(&mut self) {
        self.forget_connection().await;
        self.context.snapshot.reset();
    }

    /// The login goes first. While it is on the disk the next start signs in with it, so the account
    /// must not look signed out before it is gone.
    async fn log_out(&mut self) -> Result<(), UserFacingError> {
        self.context.clear_session().await.map_err(|error| {
            tracing::error!(%error, "could not delete a login");
            UserFacingError::new(message::NOT_SIGNED_OUT, status::INTERNAL)
        })?;
        self.disconnect().await;
        self.phase = Phase::SignedOut;
        self.context
            .require(|store, steam_id| store.clear_units(steam_id))
            .await
            .map_err(UserFacingError::internal)
    }
}

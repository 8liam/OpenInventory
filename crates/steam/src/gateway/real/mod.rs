//! Steam sign-in -> CS2 Game Coordinator session -> inventory -> storage unit contents, plus
//! moves between the inventory and units. Unit contents are copied at load time (the GC evicts a
//! unit's items when another loads) and persisted.
//!
//! Signing in to Steam does not mark the account as playing CS2. A GC session is only opened for
//! a sync, a rename, a transfer or a Terminal action, and released a few seconds later, so Steam
//! doesn't show the account as in-game (or log playtime) while the app idles.
//!
//! Every account has one [`actor`] that owns its connection and runs one [`task`] at a time. The
//! gateway handle only sends it commands and reads what is in [`context`].

mod actor;
mod connection;
mod context;
mod events;
mod item_actions;
mod login;
mod moves;
mod prepare;
mod task;
mod transfer;
mod units;

use std::sync::Arc;

use oi_core::organiser::types::PlanRequest;
use oi_core::storage::types::{StorageSnapshot, TransferRequest};
use tokio::sync::{mpsc, oneshot, watch};

use super::{GatewayFuture, StorageGateway, UnitContents, UserFacingError};
use crate::accounts::{AccountStore, SavedSession, SessionFile};
use crate::net::{BoxFuture, CmConnector};
use crate::{GcItem, ItemId, SteamError, WebCookies};
use actor::{Actor, Command, Reply};
use context::Context;
use task::Task;

/// Names an item in a failure message.
pub type NameOf = Arc<dyn Fn(&GcItem) -> String + Send + Sync>;
/// The time in milliseconds since 1970.
pub type NowMs = Arc<dyn Fn() -> i64 + Send + Sync>;

pub struct RealGatewayOptions {
    pub connector: Arc<dyn CmConnector>,
    pub store: Arc<dyn AccountStore>,
    /// Where this account's login is kept.
    pub session_file: SessionFile,
    pub session: SavedSession,
    pub name_of: NameOf,
    pub now: NowMs,
}

/// Dropping it logs the account off.
pub struct RealGateway {
    context: Arc<Context>,
    commands: mpsc::UnboundedSender<Command>,
}

/// An id that can't be one matches nothing, since the GC numbers items from 1.
fn item_id(text: &str) -> ItemId {
    prepare::parse_id(text).unwrap_or(ItemId(0))
}

impl RealGateway {
    /// Must be called inside a Tokio runtime. Nothing touches Steam until the first
    /// `ensure_connected`.
    #[must_use]
    pub fn new(options: RealGatewayOptions) -> Self {
        let session = options.session.clone();
        let context = Arc::new(Context::new(options));
        let (commands, inbox) = mpsc::unbounded_channel();
        tokio::spawn(Actor::new(Arc::clone(&context), session, inbox).run());
        Self { context, commands }
    }

    /// Commands are sent before the future is first polled, so they run in the order of the calls.
    fn send<T: Send + 'static>(
        &self,
        command: impl FnOnce(Reply<T>) -> Command,
    ) -> GatewayFuture<'static, T> {
        let (reply, answer) = oneshot::channel();
        // A dead actor drops the reply, which the answer below reports.
        let _ = self.commands.send(command(reply));
        Box::pin(async move {
            answer
                .await
                .unwrap_or_else(|_| Err(UserFacingError::not_connected()))
        })
    }

    fn run(&self, task: Task) -> GatewayFuture<'static, Vec<Arc<GcItem>>> {
        self.send(|reply| Command::Run(task, reply))
    }

    fn run_quietly(&self, task: Task) -> GatewayFuture<'static, ()> {
        let done = self.run(task);
        Box::pin(async move { done.await.map(drop) })
    }
}

impl StorageGateway for RealGateway {
    fn steam_id(&self) -> &str {
        &self.context.steam_id
    }

    fn snapshot(&self) -> StorageSnapshot {
        self.context.snapshot.snapshot()
    }

    fn subscribe(&self) -> watch::Receiver<u64> {
        self.context.snapshot.subscribe()
    }

    fn subscribe_ready(&self) -> watch::Receiver<u64> {
        self.context.subscribe_ready()
    }

    fn notify_changed(&self) {
        self.context.snapshot.touch();
    }

    fn ensure_connected(&self) {
        let _ = self.commands.send(Command::Connect);
    }

    fn reconnect(&self) -> GatewayFuture<'_, ()> {
        self.send(Command::Reconnect)
    }

    fn disconnect(&self) -> BoxFuture<'_, ()> {
        let done = self.send(Command::Disconnect);
        Box::pin(async move {
            // It only fails when the actor is gone, and the connection with it.
            let _ = done.await;
        })
    }

    fn logout(&self) -> GatewayFuture<'_, ()> {
        self.send(Command::Logout)
    }

    fn inventory(&self) -> Vec<Arc<GcItem>> {
        self.context.loose_inventory()
    }

    fn units(&self) -> Vec<UnitContents> {
        self.context.loaded_units()
    }

    fn refresh_units(&self, force: bool) -> GatewayFuture<'_, ()> {
        self.run_quietly(Task::Sync { force })
    }

    fn transfer_items(&self, request: TransferRequest) -> GatewayFuture<'_, ()> {
        self.send(|reply| Command::Transfer(request, reply))
    }

    fn transfer_plan(&self, request: PlanRequest) -> GatewayFuture<'_, ()> {
        self.send(|reply| Command::Plan(request, reply))
    }

    fn cancel_transfer(&self) {
        self.context.cancel_transfer();
    }

    fn dismiss_transfer(&self) {
        self.context.snapshot.dismiss_transfer();
    }

    fn rename_unit(&self, unit_id: &str, name: &str) -> GatewayFuture<'_, ()> {
        self.run_quietly(Task::Rename {
            unit: item_id(unit_id),
            name: name.to_owned(),
        })
    }

    fn activate_terminal(&self, terminal_id: &str) -> GatewayFuture<'_, ()> {
        self.run_quietly(Task::Activate(item_id(terminal_id)))
    }

    fn terminal_offer(&self, terminal_id: &str) -> GatewayFuture<'_, Vec<Arc<GcItem>>> {
        self.run(Task::Offer(item_id(terminal_id)))
    }

    fn request_next_offer(
        &self,
        terminal_id: &str,
        seen: Option<&str>,
    ) -> GatewayFuture<'_, Vec<Arc<GcItem>>> {
        self.run(Task::NextOffer {
            terminal: item_id(terminal_id),
            seen: seen.map(item_id),
        })
    }

    fn web_cookies(&self, refresh: bool) -> GatewayFuture<'_, WebCookies> {
        Box::pin(async move {
            let live = self
                .context
                .live()
                .ok_or_else(UserFacingError::not_connected)?;
            if let Some(cookies) = live.cookies().filter(|_| !refresh) {
                return Ok(cookies);
            }
            let cookies = live.client.web_cookies().await.map_err(|error| {
                tracing::warn!(%error, "no web session");
                match error {
                    SteamError::NotLoggedOn => UserFacingError::not_connected(),
                    _ => UserFacingError::no_web_session(),
                }
            })?;
            live.keep_cookies(cookies.clone());
            Ok(cookies)
        })
    }
}

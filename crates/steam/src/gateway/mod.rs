//! One account's storage: its inventory, its storage units and moving items between them.
//!
//! [`RealGateway`] talks to Steam. With the `fixture` feature, `fixture::FixtureSteam` replaces it.

pub(crate) mod config;
mod error;
#[cfg(feature = "fixture")]
pub mod fixture;
mod real;
mod request;
mod snapshot_store;

use std::sync::Arc;

use oi_core::organiser::types::PlanRequest;
use oi_core::storage::types::{StorageSnapshot, TransferRequest};
use tokio::sync::watch;

pub use error::UserFacingError;
pub use real::{NameOf, NowMs, RealGateway, RealGatewayOptions};

use crate::net::BoxFuture;
use crate::{GcItem, WebCookies};

pub type GatewayFuture<'a, T> = BoxFuture<'a, Result<T, UserFacingError>>;

/// The items of a storage unit that has been loaded.
#[derive(Debug, Clone, PartialEq)]
pub struct UnitContents {
    pub id: String,
    pub name: String,
    pub items: Arc<[Arc<GcItem>]>,
}

/// A request that returns a future runs to its end even if the future is dropped: the browser
/// going away must not stop a move halfway.
pub trait StorageGateway: Send + Sync {
    fn steam_id(&self) -> &str;

    fn snapshot(&self) -> StorageSnapshot;

    /// The snapshot's revision, which goes up with every change. A burst of changes may wake a
    /// receiver once, so read [`snapshot`](Self::snapshot) when it does.
    fn subscribe(&self) -> watch::Receiver<u64>;

    /// Counts how often the account got connected with its units known.
    fn subscribe_ready(&self) -> watch::Receiver<u64>;

    /// Bumps this account's snapshot revision, so pages refetch data that changed outside Steam
    /// (e.g. notes).
    fn notify_changed(&self);

    /// Connects to Steam if this account hasn't been yet. Accounts connect lazily.
    fn ensure_connected(&self);

    /// Retries the saved login after an error.
    fn reconnect(&self) -> GatewayFuture<'_, ()>;

    /// Drops the connection but keeps the saved login and cached units. Once it resolves, this
    /// gateway no longer touches either.
    fn disconnect(&self) -> BoxFuture<'_, ()>;

    /// Signs this account out for good: drops the connection, deletes its saved login and cached
    /// units.
    fn logout(&self) -> GatewayFuture<'_, ()>;

    /// Loose inventory items (storage units and their contents excluded).
    fn inventory(&self) -> Vec<Arc<GcItem>>;

    /// Contents of every loaded unit.
    fn units(&self) -> Vec<UnitContents>;

    /// Re-reads every unit from the Game Coordinator (skips unchanged ones unless forced).
    fn refresh_units(&self, force: bool) -> GatewayFuture<'_, ()>;

    /// Validates and queues a move; resolves once it is accepted. Progress is in the snapshot.
    fn transfer_items(&self, request: TransferRequest) -> GatewayFuture<'_, ()>;

    /// Validates the first step and starts an organiser plan as one cancellable job.
    fn transfer_plan(&self, request: PlanRequest) -> GatewayFuture<'_, ()>;

    /// Stops the running transfer after the item it is on.
    fn cancel_transfer(&self);

    /// Clears a finished transfer from the snapshot.
    fn dismiss_transfer(&self);

    /// Renames a storage unit and resolves once the GC reports the new name.
    fn rename_unit(&self, unit_id: &str, name: &str) -> GatewayFuture<'_, ()>;

    /// Activates a sealed Terminal. Irreversible; resolves once the GC confirms it.
    fn activate_terminal(&self, terminal_id: &str) -> GatewayFuture<'_, ()>;

    /// Asks the GC to present an active Terminal's current offer and returns the offered items.
    fn terminal_offer(&self, terminal_id: &str) -> GatewayFuture<'_, Vec<Arc<GcItem>>>;

    /// Moves an active Terminal on to its next offer. Irreversible; returns the new offered items.
    /// `seen` is the offer to give up. When another one is on the table nothing happens.
    fn request_next_offer(
        &self,
        terminal_id: &str,
        seen: Option<&str>,
    ) -> GatewayFuture<'_, Vec<Arc<GcItem>>>;

    /// Steam Community cookies, for fetching pages that have no GC equivalent. `refresh` skips
    /// the ones this connection already has.
    fn web_cookies(&self, refresh: bool) -> GatewayFuture<'_, WebCookies>;
}

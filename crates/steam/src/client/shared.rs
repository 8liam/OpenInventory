use std::sync::{Mutex, MutexGuard, PoisonError};

use tokio::sync::mpsc;

use super::SteamEvent;
use crate::gc::Inventory;

/// What the client knows right now, readable without asking the background task.
#[derive(Default)]
pub(crate) struct Status {
    pub(super) logged_on: bool,
    pub(super) playing_blocked: bool,
    pub(crate) gc_connected: bool,
    pub(crate) inventory: Inventory,
}

/// State and event listeners shared by the background task and every handle.
#[derive(Default)]
pub(crate) struct Shared {
    status: Mutex<Status>,
    listeners: Mutex<Vec<mpsc::UnboundedSender<SteamEvent>>>,
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Shared {
    /// Never hold this across an `emit` or an await.
    pub(crate) fn status(&self) -> MutexGuard<'_, Status> {
        lock(&self.status)
    }

    /// Unbounded on purpose: a listener that missed an event could wait forever for a move the
    /// GC had already confirmed.
    pub(super) fn subscribe(&self) -> mpsc::UnboundedReceiver<SteamEvent> {
        let (listener, events) = mpsc::unbounded_channel();
        lock(&self.listeners).push(listener);
        events
    }

    pub(crate) fn emit(&self, event: SteamEvent) {
        lock(&self.listeners).retain(|listener| listener.send(event.clone()).is_ok());
    }

    /// Closes every listener's channel, once the client has ended.
    pub(super) fn close(&self) {
        lock(&self.listeners).clear();
    }
}

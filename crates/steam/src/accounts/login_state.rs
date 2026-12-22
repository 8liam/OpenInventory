use std::sync::Mutex;

use oi_core::storage::types::AuthState;
use tokio::sync::watch;

use crate::sync::lock;

/// What the sign-in dialog shows, and how often that has changed.
pub(crate) struct LoginState {
    state: Mutex<AuthState>,
    changes: watch::Sender<u64>,
}

impl LoginState {
    pub(crate) fn new(state: AuthState) -> Self {
        Self {
            state: Mutex::new(state),
            changes: watch::Sender::new(0),
        }
    }

    pub(crate) fn get(&self) -> AuthState {
        lock(&self.state).clone()
    }

    pub(crate) fn set(&self, next: AuthState) {
        *lock(&self.state) = next;
        self.changes.send_modify(|count| *count += 1);
    }

    pub(crate) fn subscribe(&self) -> watch::Receiver<u64> {
        self.changes.subscribe()
    }
}

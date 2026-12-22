//! What the manager knows about the accounts and the sign-in.

use std::collections::HashMap;
use std::sync::Arc;

use oi_core::accounts::types::Account;
use oi_core::storage::types::{AccountState, AuthState, LoginResult, StorageSnapshot};
use tokio::sync::watch;
use tokio::task::AbortHandle;

use crate::gateway::StorageGateway;

/// Stops a background task when dropped.
pub(super) struct Watcher(pub AbortHandle);

impl Drop for Watcher {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Something that counts its changes, and how far we have read.
pub(super) struct Changes {
    pub source: watch::Receiver<u64>,
    pub seen: u64,
}

impl Changes {
    pub(super) fn new(source: watch::Receiver<u64>) -> Self {
        let seen = *source.borrow();
        Self { source, seen }
    }

    pub(super) fn unread(&mut self) -> u64 {
        let now = *self.source.borrow();
        now - std::mem::replace(&mut self.seen, now)
    }
}

pub(super) struct Tracked {
    pub gateway: Arc<dyn StorageGateway>,
    /// Shown until Steam reports the current name.
    pub session_name: Option<String>,
    pub changes: Changes,
    pub _watcher: Watcher,
}

pub(super) struct State {
    /// What the store holds; read again after every change to it.
    pub accounts: Vec<Account>,
    pub tracked: HashMap<String, Tracked>,
    pub sign_in: Changes,
    pub last_login: Option<LoginResult>,
    pub revision: u64,
}

impl State {
    /// Counts what the gateways and the sign-in have changed since the last call.
    pub(super) fn absorb_changes(&mut self) -> bool {
        let gateways = self.tracked.values_mut().map(|entry| &mut entry.changes);
        let news: u64 = gateways
            .chain([&mut self.sign_in])
            .map(Changes::unread)
            .sum();
        self.revision += news;
        news > 0
    }

    pub(super) fn gateways(&self) -> Vec<Arc<dyn StorageGateway>> {
        let tracked = self
            .accounts
            .iter()
            .filter_map(|account| self.tracked.get(&account.steam_id));
        tracked.map(|entry| Arc::clone(&entry.gateway)).collect()
    }

    pub(super) fn account(&self, account: &Account) -> Option<AccountState> {
        let tracked = self.tracked.get(&account.steam_id)?;
        let snapshot = tracked.gateway.snapshot();
        Some(AccountState {
            account: account.clone(),
            display_name: persona_name(&snapshot).or_else(|| tracked.session_name.clone()),
            snapshot,
        })
    }
}

pub(super) fn persona_name(snapshot: &StorageSnapshot) -> Option<String> {
    match &snapshot.auth {
        AuthState::Ready { display_name } => display_name.clone().filter(|name| !name.is_empty()),
        _ => None,
    }
}

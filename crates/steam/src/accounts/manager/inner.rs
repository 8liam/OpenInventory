//! The part of the manager its background tasks share with it.

use std::sync::{Arc, Mutex};

use oi_core::accounts::types::Account;
use oi_core::storage::types::{AppSnapshot, LoginResult};
use tokio::sync::{Mutex as AsyncMutex, mpsc, watch};

use super::super::config::UNKNOWN_ACCOUNT;
use super::super::{AccountStore, SavedSession, SessionStore, SignIn, StoreError};
use super::state::{Changes, State, Tracked, Watcher};
use super::{AccountsError, CreateGateway, ReadyAccount};
use crate::blocking;
use crate::gateway::{StorageGateway, UserFacingError};
use crate::sync::lock;

pub(super) struct Inner {
    pub store: Arc<dyn AccountStore>,
    pub sessions: SessionStore,
    pub create_gateway: CreateGateway,
    pub sign_in: Arc<dyn SignIn>,
    pub state: Mutex<State>,
    /// Held while accounts are added, changed or removed, which takes several steps.
    pub membership: AsyncMutex<()>,
    pub changes: watch::Sender<u64>,
    pub ready: Mutex<Vec<mpsc::UnboundedSender<ReadyAccount>>>,
}

pub(super) fn unknown_account() -> UserFacingError {
    UserFacingError::not_found(UNKNOWN_ACCOUNT)
}

impl Inner {
    pub(super) fn snapshot(&self) -> AppSnapshot {
        self.note_changes();
        let state = lock(&self.state);
        AppSnapshot {
            accounts: state
                .accounts
                .iter()
                .filter_map(|account| state.account(account))
                .collect(),
            login: self.sign_in.state(),
            last_login: state.last_login.clone(),
            revision: state.revision,
        }
    }

    pub(super) fn note_changes(&self) {
        let mut state = lock(&self.state);
        if state.absorb_changes() {
            self.changes.send_replace(state.revision);
        }
    }

    /// A change of our own, on top of any the gateways made.
    pub(super) fn change(&self, change: impl FnOnce(&mut State)) {
        let mut state = lock(&self.state);
        state.absorb_changes();
        change(&mut state);
        state.revision += 1;
        self.changes.send_replace(state.revision);
    }

    pub(super) fn gateway(
        &self,
        steam_id: &str,
    ) -> Result<Arc<dyn StorageGateway>, UserFacingError> {
        let state = lock(&self.state);
        let tracked = state.tracked.get(steam_id).ok_or_else(unknown_account)?;
        Ok(Arc::clone(&tracked.gateway))
    }

    /// Changes the store's accounts and reads them back.
    pub(super) async fn change_accounts<T: Send + 'static>(
        &self,
        change: impl FnOnce(&dyn AccountStore) -> Result<T, StoreError> + Send + 'static,
    ) -> Result<(T, Vec<Account>), StoreError> {
        let store = Arc::clone(&self.store);
        blocking::run(move || {
            let result = change(&*store)?;
            Ok((result, store.list_accounts()?))
        })
        .await?
    }

    pub(super) fn track(
        self: &Arc<Self>,
        session: &SavedSession,
        gateway: Arc<dyn StorageGateway>,
    ) -> Tracked {
        Tracked {
            session_name: session.display_name.clone(),
            changes: Changes::new(gateway.subscribe()),
            _watcher: watch_gateway(self, session.steam_id.clone(), &*gateway),
            gateway,
        }
    }

    /// A QR login finished: store the token, register the account and connect it (or reconnect
    /// with the new token).
    pub(super) async fn adopt(
        self: &Arc<Self>,
        session: SavedSession,
    ) -> Result<(), AccountsError> {
        let _guard = self.membership.lock().await;
        let steam_id = session.steam_id.clone();
        let file = self.sessions.for_account(&steam_id)?;
        let existing = self.gateway(&steam_id).ok();
        // Waiting matters: the old connection must not clear or overwrite the new login.
        if let Some(existing) = &existing {
            existing.disconnect().await;
        }
        let saved = session.clone();
        let ((), accounts) = self
            .change_accounts(move |store| {
                if saved.steam_id.is_empty() {
                    file.save(&saved).map_err(StoreError::new)?;
                }
                store.add_account(&saved.steam_id)
            })
            .await?;
        let gateway = (self.create_gateway)(session.clone())?;
        let mut tracked = self.track(&session, Arc::clone(&gateway));
        self.change(|state| {
            state.last_login = Some(LoginResult {
                sequence: state.last_login.as_ref().map_or(0, |last| last.sequence) + 1,
                steam_id: steam_id.clone(),
                added: existing.is_none(),
            });
            let old_name = state
                .tracked
                .remove(&steam_id)
                .and_then(|old| old.session_name);
            tracked.session_name = tracked.session_name.or(old_name);
            state.tracked.insert(steam_id, tracked);
            state.accounts = accounts;
        });
        gateway.ensure_connected();
        Ok(())
    }

    pub(super) fn announce_ready(&self, steam_id: &str) {
        let Ok(gateway) = self.gateway(steam_id) else {
            return;
        };
        let account = ReadyAccount {
            steam_id: steam_id.to_owned(),
            gateway,
        };
        lock(&self.ready).retain(|listener| listener.send(account.clone()).is_ok());
    }
}

pub(super) fn watch_sign_in(inner: &Arc<Inner>) -> Watcher {
    let mut changes = inner.sign_in.subscribe();
    let manager = Arc::downgrade(inner);
    let task = tokio::spawn(async move {
        while changes.changed().await.is_ok() {
            let Some(manager) = manager.upgrade() else {
                return;
            };
            manager.note_changes();
        }
    });
    Watcher(task.abort_handle())
}

pub(super) fn watch_gateway(
    inner: &Arc<Inner>,
    steam_id: String,
    gateway: &dyn StorageGateway,
) -> Watcher {
    let mut changes = gateway.subscribe();
    let mut ready = gateway.subscribe_ready();
    let manager = Arc::downgrade(inner);
    let task = tokio::spawn(async move {
        loop {
            let became_ready = tokio::select! {
                changed = changes.changed() => changed.map(|()| false),
                counted = ready.changed() => counted.map(|()| true),
            };
            let (Ok(became_ready), Some(manager)) = (became_ready, manager.upgrade()) else {
                return;
            };
            if became_ready {
                manager.announce_ready(&steam_id);
            } else {
                manager.note_changes();
            }
        }
    });
    Watcher(task.abort_handle())
}

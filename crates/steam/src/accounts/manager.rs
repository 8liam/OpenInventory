mod inner;
mod state;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, Weak};

use oi_core::accounts::types::AccountLabel;
use oi_core::storage::types::AppSnapshot;
use tokio::sync::{Mutex as AsyncMutex, mpsc, watch};

use super::{
    AccountStore, OnSignedIn, SavedSession, SessionStore, SessionStoreError, SignIn, StoreError,
};
use crate::blocking::BlockingError;
use crate::gateway::{StorageGateway, UserFacingError};
use crate::sync::lock;
use inner::{Inner, unknown_account, watch_sign_in};
use state::{Changes, State, Watcher};

#[derive(Debug, thiserror::Error)]
pub enum AccountsError {
    #[error(transparent)]
    Store(#[from] StoreError),
    #[error(transparent)]
    Session(#[from] SessionStoreError),
    #[error(transparent)]
    Blocking(#[from] BlockingError),
    #[error("No fixture account {0}")]
    NoFixture(String),
}

/// Builds the connection for one account. It must not touch Steam until `ensure_connected`.
pub type CreateGateway =
    Box<dyn Fn(SavedSession) -> Result<Arc<dyn StorageGateway>, AccountsError> + Send + Sync>;
pub type CreateSignIn = Box<dyn FnOnce(OnSignedIn) -> Arc<dyn SignIn>>;

pub struct AccountManagerOptions {
    pub store: Arc<dyn AccountStore>,
    pub sessions: SessionStore,
    pub create_gateway: CreateGateway,
    pub create_sign_in: CreateSignIn,
    /// Saved logins found on disk at start.
    pub saved: Vec<SavedSession>,
}

/// An account that has just connected, with its units known.
#[derive(Clone)]
pub struct ReadyAccount {
    pub steam_id: String,
    pub gateway: Arc<dyn StorageGateway>,
}

/// One Steam/GC connection per account, created for every saved login and connected on first use.
pub struct AccountManager {
    inner: Arc<Inner>,
    _sign_in_watcher: Watcher,
}

impl AccountManager {
    /// Reads and writes the store, so it blocks. Must be called inside a Tokio runtime.
    pub fn new(options: AccountManagerOptions) -> Result<Self, AccountsError> {
        for session in &options.saved {
            options.store.add_account(&session.steam_id)?;
        }
        let accounts = options.store.list_accounts()?;
        let inner = Arc::new_cyclic(|weak: &Weak<Inner>| {
            let manager = weak.clone();
            let sign_in = (options.create_sign_in)(Arc::new(move |session| {
                let manager = manager.upgrade();
                Box::pin(async move {
                    match manager {
                        Some(manager) => manager.adopt(session).await,
                        None => Ok(()),
                    }
                })
            }));
            Inner {
                store: options.store,
                sessions: options.sessions,
                create_gateway: options.create_gateway,
                state: Mutex::new(State {
                    accounts,
                    tracked: HashMap::new(),
                    sign_in: Changes::new(sign_in.subscribe()),
                    last_login: None,
                    revision: 0,
                }),
                sign_in,
                membership: AsyncMutex::new(()),
                changes: watch::Sender::new(0),
                ready: Mutex::default(),
            }
        });
        for session in options.saved {
            let gateway = (inner.create_gateway)(session.clone())?;
            let tracked = inner.track(&session, gateway);
            lock(&inner.state).tracked.insert(session.steam_id, tracked);
        }
        let watcher = watch_sign_in(&inner);
        Ok(Self {
            inner,
            _sign_in_watcher: watcher,
        })
    }

    #[must_use]
    pub fn snapshot(&self) -> AppSnapshot {
        self.inner.snapshot()
    }

    /// The app snapshot's revision. Read [`snapshot`](Self::snapshot) when it changes; a burst of
    /// changes may wake a receiver once.
    #[must_use]
    pub fn subscribe(&self) -> watch::Receiver<u64> {
        self.inner.changes.subscribe()
    }

    /// Every account that gets connected from now on, again after each reconnect.
    #[must_use]
    pub fn subscribe_ready(&self) -> mpsc::UnboundedReceiver<ReadyAccount> {
        let (listener, accounts) = mpsc::unbounded_channel();
        lock(&self.inner.ready).push(listener);
        accounts
    }

    /// The account's gateway, connecting it first if this is the first use. Fails for unknown ids.
    pub fn get(&self, steam_id: &str) -> Result<Arc<dyn StorageGateway>, UserFacingError> {
        let gateway = self.inner.gateway(steam_id)?;
        gateway.ensure_connected();
        Ok(gateway)
    }

    /// Every account's gateway (connecting each), for read-only aggregate views.
    #[must_use]
    pub fn all(&self) -> Vec<Arc<dyn StorageGateway>> {
        let gateways = lock(&self.inner.state).gateways();
        for gateway in &gateways {
            gateway.ensure_connected();
        }
        gateways
    }

    /// The accounts that have a gateway, oldest first. One whose login Steam rejected before a
    /// restart has none, until it is signed in to again.
    #[must_use]
    pub fn ids(&self) -> Vec<String> {
        let gateways = lock(&self.inner.state).gateways();
        let ids = gateways.iter().map(|gateway| gateway.steam_id().to_owned());
        ids.collect()
    }

    pub async fn start_login(&self) {
        self.inner.sign_in.start().await;
    }

    pub fn cancel_login(&self) {
        self.inner.sign_in.cancel();
    }

    pub async fn set_label(
        &self,
        steam_id: &str,
        label: Option<AccountLabel>,
    ) -> Result<(), UserFacingError> {
        let _guard = self.inner.membership.lock().await;
        let id = steam_id.to_owned();
        let labelled = self
            .inner
            .change_accounts(move |store| store.set_account_label(&id, label))
            .await
            .map_err(UserFacingError::internal)?;
        let (true, accounts) = labelled else {
            return Err(unknown_account());
        };
        self.inner.change(|state| state.accounts = accounts);
        Ok(())
    }

    /// Bumps the account's own snapshot revision, which is what each page refetches on, so open
    /// pages pick up data that changed outside Steam.
    pub fn notify_changed(&self, steam_id: &str) -> Result<(), UserFacingError> {
        self.inner.gateway(steam_id)?.notify_changed();
        Ok(())
    }

    /// Signs the account out and stops tracking it. Its value and case history stay in the
    /// database.
    pub async fn remove(&self, steam_id: &str) -> Result<(), UserFacingError> {
        let _guard = self.inner.membership.lock().await;
        self.inner.gateway(steam_id)?.logout().await?;
        let id = steam_id.to_owned();
        let ((), accounts) = self
            .inner
            .change_accounts(move |store| store.remove_account(&id))
            .await
            .map_err(UserFacingError::internal)?;
        self.inner.change(|state| {
            state.tracked.remove(steam_id);
            state.accounts = accounts;
        });
        Ok(())
    }
}

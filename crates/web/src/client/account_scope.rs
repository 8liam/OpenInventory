//! The account(s) the UI is looking at: the remembered choice, resolved against the live
//! account list.

use super::use_app_snapshot;
use crate::stores::SELECTED_ACCOUNT;
use leptos::prelude::*;
use oi_core::accounts::account_names::account_name;
use oi_core::accounts::account_scope::{AccountScope, resolve_scope};
use oi_core::storage::types::{
    AccountState, AppSnapshot, AuthState, StorageSnapshot, TransferState,
};

/// `AccountScope` with its id owned, to keep in a signal.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    All,
    One(String),
}

impl Scope {
    pub fn as_scope(&self) -> AccountScope<'_> {
        match self {
            Self::All => AccountScope::All,
            Self::One(id) => AccountScope::One(id),
        }
    }

    fn covers(&self, account: &AccountState) -> bool {
        match self {
            Self::All => true,
            Self::One(id) => account.account.steam_id == *id,
        }
    }
}

/// Which account(s) are in view; `None` when none exist.
pub fn use_account_scope() -> Memo<Option<Scope>> {
    let snapshot = use_app_snapshot();
    Memo::new(move |_| {
        let snapshot = snapshot.read();
        let accounts = snapshot.accounts.iter();
        let ids: Vec<String> = accounts
            .map(|account| account.account.steam_id.clone())
            .collect();
        SELECTED_ACCOUNT.with(|selected| match resolve_scope(selected.as_deref(), &ids)? {
            AccountScope::All => Some(Scope::All),
            AccountScope::One(id) => Some(Scope::One(id.to_owned())),
        })
    })
}

/// The accounts in view, with their live state.
pub fn use_scoped_accounts() -> Memo<Vec<AccountState>> {
    let snapshot = use_app_snapshot();
    let scope = use_account_scope();
    Memo::new(move |_| {
        let scope = scope.read();
        let snapshot = snapshot.read();
        let accounts = snapshot.accounts.iter();
        accounts
            .filter(|account| scope.as_ref().is_some_and(|scope| scope.covers(account)))
            .cloned()
            .collect()
    })
}

/// `path` with the `account=` the API requires; `None` while there is no account to ask about.
pub fn use_scoped_path(path: impl Into<Signal<String>>) -> Signal<Option<String>> {
    let path = path.into();
    let scope = use_account_scope();
    Memo::new(move |_| {
        let scope = scope.read();
        Some(scope.as_ref()?.as_scope().scoped_path(&path.read()))
    })
    .into()
}

/// The single account of a one-account page, or `None` in the all-accounts view.
pub fn use_single_account_id() -> Memo<Option<String>> {
    let scope = use_account_scope();
    Memo::new(move |_| match scope.get()? {
        Scope::All => None,
        Scope::One(id) => Some(id),
    })
}

/// The single account of a one-account page, or `None` in the all-accounts view.
pub fn use_single_account() -> Memo<Option<AccountState>> {
    let snapshot = use_app_snapshot();
    let id = use_single_account_id();
    Memo::new(move |_| {
        let id = id.get()?;
        account_by_id(&snapshot.read(), &id).cloned()
    })
}

/// The name a one-account page shows in its header and confirmations; `None` when only one
/// account is tracked, where it would be noise.
pub fn use_single_account_label() -> Memo<Option<String>> {
    let snapshot = use_app_snapshot();
    let id = use_single_account_id();
    Memo::new(move |_| {
        let id = id.get()?;
        let snapshot = snapshot.read();
        let account = account_by_id(&snapshot, &id)?;
        (snapshot.accounts.len() > 1).then(|| account_name(account).to_owned())
    })
}

/// The connection state of the account(s) being viewed. For one account it is that account's
/// snapshot; for "all" it is a combined one (summed revision, units omitted since unit ids only
/// mean something within an account).
pub fn use_storage_snapshot() -> Memo<StorageSnapshot> {
    let snapshot = use_app_snapshot();
    let scope = use_account_scope();
    Memo::new(move |_| {
        let snapshot = snapshot.read();
        let scope = scope.read();
        let viewed = match scope.as_ref() {
            Some(Scope::All) => return combined(&snapshot.accounts),
            Some(Scope::One(id)) => account_by_id(&snapshot, id),
            None => None,
        };
        viewed.map_or_else(nothing_connected, |account| account.snapshot.clone())
    })
}

fn account_by_id<'a>(snapshot: &'a AppSnapshot, id: &str) -> Option<&'a AccountState> {
    let mut accounts = snapshot.accounts.iter();
    accounts.find(|account| account.account.steam_id == id)
}

fn nothing_connected() -> StorageSnapshot {
    StorageSnapshot {
        auth: AuthState::SignedOut,
        units: Vec::new(),
        loading_units: false,
        transfer: TransferState::Idle,
        sync_error: None,
        revision: 0,
    }
}

fn combined(accounts: &[AccountState]) -> StorageSnapshot {
    let snapshots = || accounts.iter().map(|account| &account.snapshot);
    StorageSnapshot {
        auth: AuthState::Ready { display_name: None },
        units: Vec::new(),
        loading_units: snapshots().any(|snapshot| snapshot.loading_units),
        transfer: TransferState::Idle,
        sync_error: snapshots()
            .filter_map(|snapshot| snapshot.sync_error.clone())
            .find(|error| !error.is_empty()),
        revision: snapshots().map(|snapshot| snapshot.revision).sum(),
    }
}

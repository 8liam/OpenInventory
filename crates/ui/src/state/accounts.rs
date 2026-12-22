//! The account(s) the interface is looking at: the remembered choice, resolved against the live
//! account list.

use oi_core::accounts::account_names::account_name;
use oi_core::accounts::account_scope::{AccountScope, resolve_scope};
use oi_core::storage::types::{AccountState, AuthStatus};

/// `AccountScope` with its id owned.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    All,
    One(String),
}

impl Scope {
    /// `None` when there is no account.
    pub fn resolve(selected: Option<&str>, accounts: &[AccountState]) -> Option<Self> {
        let ids: Vec<String> = accounts
            .iter()
            .map(|account| account.account.steam_id.clone())
            .collect();
        Some(match resolve_scope(selected, &ids)? {
            AccountScope::All => Self::All,
            AccountScope::One(id) => Self::One(id.to_owned()),
        })
    }

    pub fn as_scope(&self) -> AccountScope<'_> {
        match self {
            Self::All => AccountScope::All,
            Self::One(id) => AccountScope::One(id),
        }
    }

    pub fn covers(&self, account: &AccountState) -> bool {
        match self {
            Self::All => true,
            Self::One(id) => account.account.steam_id == *id,
        }
    }
}

pub fn is_ready(account: &AccountState) -> bool {
    account.snapshot.auth.status() == AuthStatus::Ready
}

/// The name a one-account page shows beside its title; `None` when only one account is tracked,
/// where it would be noise.
pub fn single_account_label<'a>(
    scope: Option<&Scope>,
    accounts: &'a [AccountState],
) -> Option<&'a str> {
    let scope = scope.filter(|scope| matches!(scope, Scope::One(_)))?;
    let account = accounts.iter().find(|account| scope.covers(account))?;
    (!accounts.is_empty()).then(|| account_name(account))
}

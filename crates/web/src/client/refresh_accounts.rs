use super::{Scope, post_json, use_account_scope, use_scoped_accounts};
use crate::stores::SETTINGS;
use futures_util::future::join_all;
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::accounts::account_names::account_name;
use oi_core::copy;
use oi_core::settings::types::Settings;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::{AccountScoped, AccountState, AuthStatus};

#[derive(Clone, Copy)]
pub struct RefreshAccounts {
    /// Refreshes every connected account in view; accounts that aren't connected are skipped.
    pub refresh: Callback<()>,
    pub busy: Signal<bool>,
    /// Which accounts failed and why, or `None` when the last refresh fully succeeded.
    pub error: Signal<Option<String>>,
    /// False when no account in view is connected, so there is nothing to refresh.
    pub can_refresh: Signal<bool>,
    /// What a refresh covers: `all accounts` or the account's name.
    pub scope_label: Signal<String>,
    /// How many accounts in view are left out because they aren't connected.
    pub skipped: Signal<usize>,
}

fn is_ready(account: &AccountState) -> bool {
    account.snapshot.auth.status() == AuthStatus::Ready
}

/// Re-reads prices and storage units for the account(s) in view, reporting each failure by
/// account.
pub fn use_refresh_accounts() -> RefreshAccounts {
    let scope = use_account_scope();
    let scoped = use_scoped_accounts();
    let busy = RwSignal::new(false);
    let error = RwSignal::new(None);
    let ready_count = Memo::new(move |_| {
        let accounts = scoped.read();
        accounts.iter().filter(|account| is_ready(account)).count()
    });
    let refresh = Callback::new(move |()| {
        busy.set(true);
        error.set(None);
        let path = format!(
            "{}?{}",
            storage_api::REFRESH,
            SETTINGS.with_untracked(Settings::price_query)
        );
        let accounts = scoped.get_untracked().into_iter().filter(is_ready);
        let requests = accounts.map(|account| refresh_account(path.clone(), account));
        let requests = join_all(requests);
        spawn_local(async move {
            let failures: Vec<String> = requests.await.into_iter().flatten().collect();
            let failed = !failures.is_empty();
            // The page may be gone by now, and its signals with it.
            error.try_set(failed.then(|| copy::refresh::failed(&failures)));
            busy.try_set(false);
        });
    });
    let scope_label = Memo::new(move |_| {
        let accounts = scoped.read();
        match accounts.first() {
            Some(only) if scope.get() != Some(Scope::All) => account_name(only).to_owned(),
            _ => copy::refresh::ALL_ACCOUNTS.to_owned(),
        }
    });
    RefreshAccounts {
        refresh,
        busy: busy.into(),
        error: error.into(),
        can_refresh: Signal::derive(move || ready_count.get() > 0),
        scope_label: scope_label.into(),
        skipped: Signal::derive(move || scoped.read().len() - ready_count.get()),
    }
}

/// What went wrong, if anything.
async fn refresh_account(path: String, account: AccountState) -> Option<String> {
    let body = AccountScoped {
        account_id: account.account.steam_id.clone(),
    };
    let failure = post_json(&path, &body).await.err()?;
    Some(copy::accounts::banner_for(
        account_name(&account),
        &failure.to_string(),
    ))
}

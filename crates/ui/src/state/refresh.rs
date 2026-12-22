use super::AppState;
use super::accounts::{Scope, is_ready};
use super::post::post;
use futures::future::join_all;
use gpui::{Context, Entity, SharedString, Task};
use oi_core::accounts::account_names::account_name;
use oi_core::copy;
use oi_core::storage::config::storage_api;

/// Re-reads prices and storage units for the account(s) in view, reporting each failure by
/// account.
pub struct RefreshAccounts {
    app: Entity<AppState>,
    running: Option<Task<()>>,
    error: Option<SharedString>,
}

impl RefreshAccounts {
    pub fn new(app: Entity<AppState>) -> Self {
        Self {
            app,
            running: None,
            error: None,
        }
    }

    pub fn is_busy(&self) -> bool {
        self.running.is_some()
    }

    /// Which accounts failed and why, or `None` when the last refresh fully succeeded.
    pub fn error(&self) -> Option<SharedString> {
        self.error.clone()
    }

    /// Accounts that aren't connected are skipped.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let app = self.app.read(cx);
        let path = format!("{}?{}", storage_api::REFRESH, app.settings().price_query());
        let accounts = app
            .scoped_accounts()
            .into_iter()
            .filter(|account| is_ready(account));
        let requests: Vec<_> = accounts
            .map(|account| {
                let answer = post(path.clone(), &account.account.steam_id, cx);
                let name = account_name(account).to_owned();
                async move {
                    let error = answer.await.err()?.to_string();
                    Some(copy::accounts::banner_for(&name, &error))
                }
            })
            .collect();
        self.error = None;
        self.running = Some(cx.spawn(async move |this, cx| {
            let failures: Vec<String> = join_all(requests).await.into_iter().flatten().collect();
            // The page may be gone by now.
            let _ = this.update(cx, |this, cx| {
                let failed = !failures.is_empty();
                this.error = failed.then(|| copy::refresh::failed(&failures).into());
                this.running = None;
                cx.notify();
            });
        }));
        cx.notify();
    }
}

impl AppState {
    /// What a refresh covers: `all accounts` or the account's name.
    pub fn refresh_scope(&self) -> &str {
        let accounts = self.scoped_accounts();
        match accounts.first() {
            Some(only) if self.scope() != Some(Scope::All) => account_name(only),
            _ => copy::refresh::ALL_ACCOUNTS,
        }
    }

    /// The name of the button that refreshes them.
    pub fn refresh_label(&self) -> SharedString {
        copy::refresh::aria_for(self.refresh_scope()).into()
    }

    /// How many accounts in view a refresh leaves out, because they are not connected.
    pub fn skipped_by_refresh(&self) -> usize {
        let accounts = self.scoped_accounts().into_iter();
        accounts.filter(|account| !is_ready(account)).count()
    }
}

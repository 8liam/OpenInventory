use super::AppState;
use super::accounts::is_ready;
use super::post::{post, post_json};
use crate::platform::{LocalFuture, RequestError};
use gpui::{App, Context, SharedString};
use oi_core::accounts::types::AccountLabel;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::AppSnapshot;
use serde_json::json;

/// What the user can ask the server to try again for one account.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccountAction {
    /// Open the CS2 session and read the inventory.
    Resync,
    /// Sign in with the saved login.
    Reconnect,
}

/// How the last try went, unless it worked.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ActionState {
    Running,
    Failed(SharedString),
}

impl AppState {
    pub fn action(&self, action: AccountAction, account_id: &str) -> Option<&ActionState> {
        self.actions.get(&(action, account_id.to_owned()))
    }

    pub fn act(&mut self, action: AccountAction, account_id: &str, cx: &mut Context<Self>) {
        let path = match action {
            AccountAction::Resync => {
                format!("{}?{}", storage_api::REFRESH, self.settings().price_query())
            }
            AccountAction::Reconnect => storage_api::ACCOUNT_RECONNECT.to_owned(),
        };
        let answer = post(path, account_id, cx);
        let key = (action, account_id.to_owned());
        self.actions.insert(key.clone(), ActionState::Running);
        cx.spawn(async move |this, cx| {
            let answer = answer.await;
            // The app may be gone by now.
            let _ = this.update(cx, |this, cx| {
                match answer {
                    Ok(()) => this.actions.remove(&key),
                    Err(error) => {
                        let failed = ActionState::Failed(error.to_string().into());
                        this.actions.insert(key, failed)
                    }
                };
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// A failed Reconnect says nothing about an account that is connected by now.
    pub(super) fn forget_solved_failures(&mut self, snapshot: &AppSnapshot) {
        for account in snapshot.accounts.iter().filter(|account| is_ready(account)) {
            let key = (AccountAction::Reconnect, account.account.steam_id.clone());
            if matches!(self.actions.get(&key), Some(ActionState::Failed(_))) {
                self.actions.remove(&key);
            }
        }
    }

    /// Signs the account out and forgets it. Its history stays on the server.
    pub fn remove_account(
        &self,
        account_id: &str,
        cx: &App,
    ) -> LocalFuture<Result<(), RequestError>> {
        post(storage_api::ACCOUNT_REMOVE.to_owned(), account_id, cx)
    }

    /// `None` takes the label off.
    pub fn label_account(
        &self,
        account_id: &str,
        label: Option<AccountLabel>,
        cx: &App,
    ) -> LocalFuture<Result<(), RequestError>> {
        let body = json!({ "accountId": account_id, "label": label });
        post_json(storage_api::ACCOUNT_LABEL.to_owned(), &body, cx)
    }
}

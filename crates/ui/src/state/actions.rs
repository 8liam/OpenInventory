use super::AppState;
use super::app_state::post;
use gpui::{Context, SharedString};
use oi_core::storage::config::storage_api;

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
}

use super::{CasesPage, is_running};
use crate::state::{Scope, post};
use gpui::{Context, SharedString, Task};
use oi_core::storage::config::storage_api;

/// How the last request to read the history went.
#[derive(Default)]
pub struct HistorySync {
    asking: Option<Task<()>>,
    error: Option<SharedString>,
}

impl HistorySync {
    pub fn is_pending(&self) -> bool {
        self.asking.is_some()
    }

    /// Why the server did not begin.
    pub fn error(&self) -> Option<SharedString> {
        self.error.clone()
    }
}

impl CasesPage {
    /// Asks the server to read the account's history. It answers once it has begun, and the page
    /// then follows how far it is.
    pub(super) fn start_sync(&mut self, cx: &mut Context<Self>) {
        let is_running = self
            .response(cx)
            .is_some_and(|response| is_running(&response));
        if is_running || self.sync.is_pending() {
            return;
        }
        let Some(Scope::One(account_id)) = self.app.read(cx).scope() else {
            return;
        };
        let answer = post(storage_api::CASES_SYNC.to_owned(), &account_id, cx);
        self.sync.error = None;
        self.sync.asking = Some(cx.spawn(async move |this, cx| {
            let answer = answer.await;
            // The page may be gone by now.
            let _ = this.update(cx, |this, cx| {
                this.sync.asking = None;
                match answer {
                    Ok(()) => this.fetch_again(cx),
                    Err(error) => this.sync.error = Some(error.to_string().into()),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }
}

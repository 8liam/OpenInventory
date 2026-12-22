//! What the made-up Steam was asked, and the ways a test makes it misbehave.

use oi_core::storage::types::AuthState;
use oi_steam::gateway::{StorageGateway, UserFacingError};
use std::collections::HashMap;
use std::sync::{Arc, Condvar, Mutex, MutexGuard};
use std::time::Duration;
use tokio::sync::watch;

/// Longer than anything here takes. Only a test that is about to fail waits this long.
pub const PATIENCE: Duration = Duration::from_secs(60);

/// How one account is unwell, on top of what the fixture says about it.
#[derive(Clone, Default)]
pub struct Trouble {
    /// Stands in for the account's connection. Its items are gone while it is not ready.
    pub auth: Option<AuthState>,
    pub sync_error: Option<String>,
}

impl Trouble {
    pub fn is_offline(&self) -> bool {
        let ready = |auth: &AuthState| matches!(auth, AuthState::Ready { .. });
        self.auth.as_ref().is_some_and(|auth| !ready(auth))
    }
}

#[derive(Default)]
struct State {
    log: Vec<String>,
    /// What the next call of an operation fails with, per operation.
    refusals: Vec<(&'static str, UserFacingError)>,
    /// Operations that wait until the test lets them go.
    gates: HashMap<&'static str, watch::Sender<()>>,
    trouble: HashMap<String, Trouble>,
    gateways: HashMap<String, Arc<dyn StorageGateway>>,
}

/// Shared by every gateway and the sign-in of one made-up Steam.
#[derive(Default)]
pub struct Tap {
    state: Mutex<State>,
    noted: Condvar,
}

impl Tap {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap()
    }

    pub(super) fn note(&self, entry: String) {
        self.state().log.push(entry);
        self.noted.notify_all();
    }

    pub(super) fn track(&self, steam_id: &str, gateway: Arc<dyn StorageGateway>) {
        self.state().gateways.insert(steam_id.to_owned(), gateway);
    }

    /// Everything Steam was asked to do so far, oldest first.
    pub fn log(&self) -> Vec<String> {
        self.state().log.clone()
    }

    /// The requests that start with `start`.
    pub fn asked(&self, start: &str) -> Vec<String> {
        let log = self.log().into_iter();
        log.filter(|entry| entry.starts_with(start)).collect()
    }

    pub fn forget(&self) {
        self.state().log.clear();
    }

    /// Waits until Steam has been asked for something that starts with `start`.
    #[track_caller]
    pub fn until_asked(&self, start: &str) {
        let asked = |state: &mut State| !state.log.iter().any(|entry| entry.starts_with(start));
        let (state, waited) = self
            .noted
            .wait_timeout_while(self.state(), PATIENCE, asked)
            .unwrap();
        assert!(
            !waited.timed_out(),
            "Steam was never asked for {start}: {:?}",
            state.log
        );
    }

    /// The next `operation` fails as Steam would make it fail.
    pub fn refuse(&self, operation: &'static str, status: u16, message: &str) {
        let refusal = UserFacingError::new(message, status);
        self.state().refusals.push((operation, refusal));
    }

    pub(super) fn refusal(&self, operation: &str) -> Option<UserFacingError> {
        let mut state = self.state();
        let next = state
            .refusals
            .iter()
            .position(|(name, _)| *name == operation);
        Some(state.refusals.remove(next?).1)
    }

    /// Every `operation` from now on waits for [`let_go`](Self::let_go).
    pub fn hold(&self, operation: &'static str) {
        self.state().gates.insert(operation, watch::Sender::new(()));
    }

    pub fn let_go(&self, operation: &str) {
        // The waiting ones notice that nobody holds the gate any more.
        self.state().gates.remove(operation);
    }

    pub(super) async fn pass(&self, operation: &str) {
        let gate = self
            .state()
            .gates
            .get(operation)
            .map(watch::Sender::subscribe);
        if let Some(mut gate) = gate {
            while gate.changed().await.is_ok() {}
        }
    }

    pub(super) fn trouble_of(&self, steam_id: &str) -> Trouble {
        self.state()
            .trouble
            .get(steam_id)
            .cloned()
            .unwrap_or_default()
    }

    /// Changes how an account is unwell, and tells the server as Steam would.
    pub fn trouble(&self, steam_id: &str, change: impl FnOnce(&mut Trouble)) {
        let gateway = {
            let mut state = self.state();
            change(state.trouble.entry(steam_id.to_owned()).or_default());
            state.gateways.get(steam_id).cloned()
        };
        gateway
            .unwrap_or_else(|| panic!("{steam_id} has no connection"))
            .notify_changed();
    }

    /// The account is well again at Steam, and nobody is told: the next sign-in finds out.
    pub fn mend(&self, steam_id: &str) {
        self.state().trouble.remove(steam_id);
    }

    /// The account as Steam has it, for what happens there without the app: CS2 on another
    /// computer, say. Nothing done through it is written down.
    pub fn elsewhere(&self, steam_id: &str) -> Arc<dyn StorageGateway> {
        let gateway = self.state().gateways.get(steam_id).cloned();
        gateway.unwrap_or_else(|| panic!("{steam_id} has no connection"))
    }

    /// The connection to Steam is gone, with these words.
    pub fn disconnect(&self, steam_id: &str, message: &str) {
        let message = message.to_owned();
        self.trouble(steam_id, |trouble| {
            trouble.auth = Some(AuthState::Error { message });
        });
    }
}

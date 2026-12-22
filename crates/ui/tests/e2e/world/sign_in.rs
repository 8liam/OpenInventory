//! Steam's side of a QR sign-in, with the phone in the test's hand.

use super::tap::Tap;
use oi_core::storage::types::AuthState;
use oi_steam::accounts::{OnSignedIn, SavedSession, SignIn};
use oi_steam::net::BoxFuture;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use tokio::runtime::Handle;
use tokio::sync::watch;

const START: &str = "qr";
/// What the Steam client says once the code was scanned.
pub const APPROVE: &str = "Approve the sign-in in the Steam app…";
const NO_CODE: &str = "Could not start Steam QR login: ";

/// What the server gave the sign-in when it started.
struct Plugged {
    on_signed_in: OnSignedIn,
    sessions: HashMap<String, SavedSession>,
    /// Where the server works, known from the first start on.
    runtime: Option<Handle>,
}

pub struct Qr {
    tap: Arc<Tap>,
    code: String,
    state: Mutex<AuthState>,
    changes: watch::Sender<u64>,
    plugged: Mutex<Option<Plugged>>,
}

impl Qr {
    pub fn new(tap: Arc<Tap>, code: String) -> Self {
        Self {
            tap,
            code,
            state: Mutex::new(AuthState::SignedOut),
            changes: watch::Sender::new(0),
            plugged: Mutex::default(),
        }
    }

    pub(super) fn plug_in(
        &self,
        on_signed_in: OnSignedIn,
        sessions: HashMap<String, SavedSession>,
    ) {
        self.set(AuthState::SignedOut);
        *self.plugged.lock().unwrap() = Some(Plugged {
            on_signed_in,
            sessions,
            runtime: None,
        });
    }

    fn set(&self, next: AuthState) {
        *self.state.lock().unwrap() = next;
        self.changes.send_modify(|count| *count += 1);
    }

    /// The phone has read the code.
    pub fn scan(&self) {
        let detail = APPROVE.to_owned();
        self.set(AuthState::Connecting { detail });
    }

    /// Steam gives up on the code.
    pub fn fail(&self, message: &str) {
        let message = message.to_owned();
        self.set(AuthState::Error { message });
    }

    /// The owner of `steam_id` approves the sign-in in the Steam app.
    pub fn approve(self: &Arc<Self>, steam_id: &str) {
        let (on_signed_in, session, runtime) = {
            let plugged = self.plugged.lock().unwrap();
            let plugged = plugged.as_ref().unwrap();
            let session = plugged.sessions.get(steam_id).unwrap();
            let runtime = plugged.runtime.clone().unwrap();
            (Arc::clone(&plugged.on_signed_in), session.clone(), runtime)
        };
        let qr = Arc::clone(self);
        runtime.spawn(async move {
            qr.set(AuthState::SignedOut);
            if let Err(error) = on_signed_in(session).await {
                qr.fail(&error.to_string());
            }
        });
    }
}

impl SignIn for Qr {
    fn state(&self) -> AuthState {
        self.state.lock().unwrap().clone()
    }

    fn subscribe(&self) -> watch::Receiver<u64> {
        self.changes.subscribe()
    }

    fn start(&self) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            self.tap.note("qr start".to_owned());
            if let Some(plugged) = self.plugged.lock().unwrap().as_mut() {
                plugged.runtime = Some(Handle::current());
            }
            self.tap.pass(START).await;
            self.set(match self.tap.refusal(START) {
                Some(refusal) => AuthState::Error {
                    message: format!("{NO_CODE}{}", refusal.message),
                },
                None => AuthState::QrPending {
                    qr_svg: self.code.clone(),
                },
            });
        })
    }

    fn cancel(&self) {
        self.tap.note("qr cancel".to_owned());
        self.set(AuthState::SignedOut);
    }
}

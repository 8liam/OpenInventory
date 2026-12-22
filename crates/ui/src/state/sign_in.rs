use super::AppState;
use super::post::post_json;
use crate::platform::{LocalFuture, RequestError};
use gpui::{App, Context, FocusHandle};
use oi_core::storage::config::storage_api;
use oi_core::storage::types::{AccountState, AuthState, LoginResult};
use serde_json::json;

/// What there is to see of a sign-in before the first snapshot.
static SIGNED_OUT: AuthState = AuthState::SignedOut;

/// How the last sign-in from the dialog ended. It is said above the page until it is dismissed.
#[derive(Clone, Debug)]
pub struct SignInOutcome {
    /// The account that signed in.
    pub steam_id: String,
    /// Whether it is a new one.
    pub added: bool,
    /// The account that should have signed in again, if it was about one.
    pub target: Option<String>,
    /// The focus of the banner that says it.
    pub focus: FocusHandle,
}

impl AppState {
    /// The sign-in with a QR code that is under way; signed out when none is.
    pub fn login(&self) -> &AuthState {
        let login = self.snapshot.as_ref().map(|snapshot| &snapshot.login);
        login.unwrap_or(&SIGNED_OUT)
    }

    /// The last sign-in that finished since the server started.
    pub fn last_login(&self) -> Option<&LoginResult> {
        self.snapshot.as_ref()?.last_login.as_ref()
    }

    pub fn account(&self, id: &str) -> Option<&AccountState> {
        let mut accounts = self.accounts().iter();
        accounts.find(|account| account.account.steam_id == id)
    }

    /// Asks for a QR code, which then is in [`login`](Self::login).
    pub fn start_sign_in(&self, cx: &App) -> LocalFuture<Result<(), RequestError>> {
        post_json(storage_api::ACCOUNT_LOGIN.to_owned(), &json!({}), cx)
    }

    pub fn sign_in_outcome(&self) -> Option<&SignInOutcome> {
        self.sign_in_outcome.as_ref()
    }

    pub fn announce_sign_in(&mut self, outcome: SignInOutcome, cx: &mut Context<Self>) {
        self.sign_in_outcome = Some(outcome);
        cx.notify();
    }

    pub fn dismiss_sign_in(&mut self, cx: &mut Context<Self>) {
        self.sign_in_outcome = None;
        cx.notify();
    }
}

/// Calls off the sign-in that is under way, or clears a failed one. Steam would otherwise hold its
/// QR code until it runs out.
pub fn cancel_sign_in(cx: &mut App) {
    let answer = post_json(storage_api::ACCOUNT_LOGIN_CANCEL.to_owned(), &json!({}), cx);
    cx.spawn(async move |_| {
        if let Err(error) = answer.await {
            tracing::warn!(%error, "the sign-in was not called off");
        }
    })
    .detach();
}

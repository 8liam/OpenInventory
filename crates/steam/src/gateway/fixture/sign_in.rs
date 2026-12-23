use oi_core::storage::types::AuthState;
use tokio::sync::watch;

use super::FixtureSteam;
use crate::accounts::{LoginState, OnSignedIn, SavedSession, SignIn};
use crate::net::BoxFuture;

/// The QR sign-in follows the scenario.
pub(super) struct FixtureSignIn {
    steam: FixtureSteam,
    login: LoginState,
    on_signed_in: OnSignedIn,
}

impl FixtureSignIn {
    pub(super) fn new(steam: FixtureSteam, on_signed_in: OnSignedIn) -> Self {
        Self {
            login: LoginState::new(steam.0.scenario.login.clone()),
            steam,
            on_signed_in,
        }
    }

    fn added(&self) -> Option<SavedSession> {
        let world = &self.steam.0;
        let account = world.accounts.get(world.scenario.login_adds.as_ref()?)?;
        Some(account.session.clone())
    }
}

impl SignIn for FixtureSignIn {
    fn state(&self) -> AuthState {
        self.login.get()
    }

    fn subscribe(&self) -> watch::Receiver<u64> {
        self.login.subscribe()
    }

    fn start(&self) -> BoxFuture<'_, ()> {
        Box::pin(async move {
            let start = self.steam.0.scenario.login_start.clone();
            self.login.set(start.unwrap_or(AuthState::SignedOut));
            let Some(session) = self.added() else {
                return;
            };
            self.login.set(AuthState::SignedOut);
            if let Err(error) = (self.on_signed_in)(session).await {
                tracing::error!(%error, "could not add the fixture account");
            }
        })
    }

    fn cancel(&self) {
        self.login.set(AuthState::SignedOut);
    }
}

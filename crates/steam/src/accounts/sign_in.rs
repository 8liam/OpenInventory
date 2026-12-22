use std::sync::{Arc, Mutex};

use oi_core::storage::config::storage_limits::QR_LOGIN_TIMEOUT;
use oi_core::storage::types::AuthState;
use tokio::sync::{oneshot, watch};
use tokio::task::AbortHandle;

use super::config::{APPROVE_SIGN_IN, SIGN_IN_TIMED_OUT};
use super::{AccountsError, LoginState, SavedSession};
use crate::net::{BoxFuture, CmConnector};
use crate::sync::lock;
use crate::{QrEvent, QrLogin, SignedIn, qr_code};

/// Receives the login of whoever approved the sign-in. The dialog closes once it is done.
pub type OnSignedIn =
    Arc<dyn Fn(SavedSession) -> BoxFuture<'static, Result<(), AccountsError>> + Send + Sync>;

/// The sign-in dialog. It is not tied to an account: whoever approves it in the Steam app is the
/// account that gets added.
pub trait SignIn: Send + Sync {
    fn state(&self) -> AuthState;
    /// Counts the changes to [`state`](Self::state).
    fn subscribe(&self) -> watch::Receiver<u64>;
    /// Starts a new attempt, replacing any in progress. Resolves once the QR code is showing or
    /// the attempt is over.
    fn start(&self) -> BoxFuture<'_, ()>;
    /// Abandons the attempt in progress, if any.
    fn cancel(&self);
}

#[derive(Default)]
struct Attempts {
    /// Number of the latest attempt.
    latest: u64,
    /// `None` when no attempt is waiting for the user.
    pending: Option<AbortHandle>,
}

impl Attempts {
    fn stop(&mut self) {
        if let Some(attempt) = self.pending.take() {
            attempt.abort();
        }
    }
}

struct Shared {
    connector: Arc<dyn CmConnector>,
    on_signed_in: OnSignedIn,
    login: LoginState,
    /// Held while the state changes, so an attempt that was just replaced can't show anything.
    attempts: Mutex<Attempts>,
}

/// Runs Steam's QR sign-in.
pub struct SteamSignIn(Arc<Shared>);

impl SteamSignIn {
    #[must_use]
    pub fn new(connector: Arc<dyn CmConnector>, on_signed_in: OnSignedIn) -> Self {
        Self(Arc::new(Shared {
            connector,
            on_signed_in,
            login: LoginState::new(AuthState::SignedOut),
            attempts: Mutex::default(),
        }))
    }
}

impl SignIn for SteamSignIn {
    fn state(&self) -> AuthState {
        self.0.login.get()
    }

    fn subscribe(&self) -> watch::Receiver<u64> {
        self.0.login.subscribe()
    }

    fn start(&self) -> BoxFuture<'_, ()> {
        let (started, showing) = oneshot::channel();
        {
            let mut attempts = lock(&self.0.attempts);
            attempts.stop();
            attempts.latest += 1;
            let attempt = Attempt {
                shared: Arc::clone(&self.0),
                number: attempts.latest,
            };
            attempts.pending = Some(tokio::spawn(attempt.run(started)).abort_handle());
        }
        Box::pin(async move {
            // An attempt that ends without a code drops its half.
            let _ = showing.await;
        })
    }

    fn cancel(&self) {
        let mut attempts = lock(&self.0.attempts);
        attempts.stop();
        self.0.login.set(AuthState::SignedOut);
    }
}

impl Drop for SteamSignIn {
    fn drop(&mut self) {
        lock(&self.0.attempts).stop();
    }
}

struct Attempt {
    shared: Arc<Shared>,
    number: u64,
}

impl Attempt {
    async fn run(self, started: oneshot::Sender<()>) {
        let connector = Arc::clone(&self.shared.connector);
        let begun = QrLogin::begin(connector, QR_LOGIN_TIMEOUT).await;
        let shown = begun.map_err(|error| error.to_string()).and_then(|login| {
            match self.show_code(login.challenge_url()) {
                Ok(()) => Ok(login),
                Err(error) => Err(error.to_string()),
            }
        });
        let mut login = match shown {
            Ok(login) => login,
            Err(error) => return self.fail(format!("Could not start Steam QR login: {error}")),
        };
        // Nobody may be waiting any more.
        let _ = started.send(());

        let mut scanned = false;
        while let Some(event) = login.next_event().await {
            match event {
                QrEvent::ChallengeRefreshed(url) if !scanned => {
                    if let Err(error) = self.show_code(&url) {
                        return self.fail(format!("Login failed: {error}"));
                    }
                }
                // The code did its job; the dialog waits for the approval now.
                QrEvent::ChallengeRefreshed(_) => {}
                QrEvent::Scanned => {
                    scanned = true;
                    self.show(AuthState::Connecting {
                        detail: APPROVE_SIGN_IN.to_owned(),
                    });
                }
                QrEvent::Authenticated(signed_in) => return self.finish(signed_in).await,
                QrEvent::TimedOut => return self.fail(SIGN_IN_TIMED_OUT.to_owned()),
                QrEvent::Failed(error) => return self.fail(format!("Login failed: {error}")),
            }
        }
    }

    fn show_code(&self, url: &str) -> Result<(), qr_code::TextTooLong> {
        let qr_svg = qr_code::svg(url)?;
        self.show(AuthState::QrPending { qr_svg });
        Ok(())
    }

    fn show(&self, state: AuthState) {
        let attempts = lock(&self.shared.attempts);
        if attempts.latest == self.number && attempts.pending.is_some() {
            self.shared.login.set(state);
        }
    }

    /// Ends the attempt, unless it was replaced or cancelled before.
    fn claim(&self) -> bool {
        let mut attempts = lock(&self.shared.attempts);
        attempts.latest == self.number && attempts.pending.take().is_some()
    }

    fn fail(&self, message: String) {
        let mut attempts = lock(&self.shared.attempts);
        if attempts.latest == self.number && attempts.pending.take().is_some() {
            self.shared.login.set(AuthState::Error { message });
        }
    }

    /// From here on nothing aborts this task, so an approved login is always stored whole.
    async fn finish(&self, signed_in: SignedIn) {
        if !self.claim() {
            return;
        }
        let stored = (self.shared.on_signed_in)(SavedSession {
            steam_id: signed_in.refresh_token.steam_id().to_string(),
            refresh_token: signed_in.refresh_token.expose().to_owned(),
            account_name: signed_in.account_name,
            display_name: None,
        });
        let state = match stored.await {
            Ok(()) => AuthState::SignedOut,
            Err(error) => AuthState::Error {
                message: format!("Login failed: {error}"),
            },
        };
        let attempts = lock(&self.shared.attempts);
        if attempts.latest == self.number {
            self.shared.login.set(state);
        }
    }
}

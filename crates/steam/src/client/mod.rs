//! A logged-on Steam client for one account.

mod actor;
mod config;
mod cookies;
mod logon;
mod online;
mod shared;

use std::sync::Arc;

use tokio::sync::{mpsc, oneshot};
use tokio::time::timeout;

pub use cookies::WebCookies;
pub(crate) use shared::Shared;

use crate::gc::GcEvent;
use crate::net::{CmConnector, ConnectError, FrameError};
use crate::{EResult, GcItem, RefreshToken, SteamId, TokenError};
use actor::Actor;
use config::WEB_COOKIES_TIMEOUT;

#[derive(Debug, Clone)]
pub struct LogOnOptions {
    pub refresh_token: RefreshToken,
    /// Log on again by itself when the connection drops or Steam moves us elsewhere. Without it
    /// those end the client. A first logon that Steam puts off is retried either way.
    pub auto_relogin: bool,
}

#[derive(Debug, Clone)]
pub enum SteamEvent {
    /// Also sent again after every automatic relogin, which is never still playing.
    LoggedOn,
    /// The name friends see. Sent after each logon, and when it changes.
    PersonaName(String),
    /// `blocked` means another device is playing a game (`app_id`) on this account, so the GC
    /// will not talk to us.
    PlayingState {
        blocked: bool,
        app_id: u32,
    },
    /// The session was lost and the client is logging on again.
    Disconnected {
        eresult: EResult,
    },
    /// The client has stopped. Nothing follows this.
    Ended(EndReason),
    Gc(GcEvent),
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum EndReason {
    #[error("Logged off")]
    LoggedOff,
    /// Steam refused the logon or ended the session. The code says whether the token is dead,
    /// logins are throttled or another client took over.
    #[error("{0}")]
    Refused(EResult),
    #[error(transparent)]
    Connect(#[from] ConnectError),
    #[error(transparent)]
    Frame(#[from] FrameError),
}

impl EndReason {
    #[must_use]
    pub fn eresult(&self) -> Option<EResult> {
        match self {
            Self::Refused(eresult) => Some(*eresult),
            Self::LoggedOff | Self::Connect(_) | Self::Frame(_) => None,
        }
    }
}

#[derive(Debug, Clone, thiserror::Error)]
pub enum SteamError {
    #[error("Not logged on to Steam")]
    NotLoggedOn,
    #[error("Steam did not answer in time")]
    TimedOut,
    #[error("{0}")]
    Refused(EResult),
    #[error(transparent)]
    Token(#[from] TokenError),
    #[error(transparent)]
    Frame(#[from] FrameError),
    #[error("The message could not be encoded")]
    Unencodable,
    #[error("The system has no random numbers")]
    NoRandomness,
}

type CookieReply = oneshot::Sender<Result<WebCookies, SteamError>>;

enum Command {
    SetPlaying(bool),
    SendGc { kind: u32, body: Vec<u8> },
    WebCookies(CookieReply),
    LogOff,
}

/// Handle to a client running in the background. Clones share it; it logs off when the last one
/// is dropped.
#[derive(Clone)]
pub struct SteamClient {
    steam_id: SteamId,
    commands: mpsc::UnboundedSender<Command>,
    shared: Arc<Shared>,
}

impl SteamClient {
    /// Starts logging on. The receiver gets every event from the start; progress and failure
    /// are only reported there. Must be called inside a Tokio runtime.
    #[must_use]
    pub fn log_on(
        connector: Arc<dyn CmConnector>,
        options: LogOnOptions,
    ) -> (Self, mpsc::UnboundedReceiver<SteamEvent>) {
        let shared = Arc::new(Shared::default());
        let events = shared.subscribe();
        let (commands, inbox) = mpsc::unbounded_channel();
        let steam_id = options.refresh_token.steam_id();
        tokio::spawn(Actor::new(connector, options, inbox, Arc::clone(&shared)).run());
        (
            Self {
                steam_id,
                commands,
                shared,
            },
            events,
        )
    }

    /// The account the refresh token belongs to.
    #[must_use]
    pub fn steam_id(&self) -> SteamId {
        self.steam_id
    }

    /// Every event from now on. The channel closes when the client ends.
    #[must_use]
    pub fn subscribe(&self) -> mpsc::UnboundedReceiver<SteamEvent> {
        self.shared.subscribe()
    }

    #[must_use]
    pub fn is_logged_on(&self) -> bool {
        self.shared.status().logged_on
    }

    /// Whether another device is playing on this account.
    #[must_use]
    pub fn is_playing_blocked(&self) -> bool {
        self.shared.status().playing_blocked
    }

    #[must_use]
    pub fn has_gc_session(&self) -> bool {
        self.shared.status().gc_connected
    }

    /// Everything the GC has told us about, including the items of a storage unit it loaded.
    /// Empty before the first GC session, and kept after one ends.
    #[must_use]
    pub fn inventory(&self) -> Vec<Arc<GcItem>> {
        self.shared.status().inventory.items().to_vec()
    }

    /// Shows the account as playing CS2, which opens a GC session: wait for
    /// [`GcEvent::Connected`]. Hellos are retried for as long as we are playing. Never kicks
    /// another device.
    pub fn play_cs2(&self) -> Result<(), SteamError> {
        self.command(Command::SetPlaying(true))
    }

    /// Stops playing, which ends the GC session without an event.
    pub fn stop_playing(&self) -> Result<(), SteamError> {
        self.command(Command::SetPlaying(false))
    }

    /// Sends a protobuf message to the CS2 GC. It only arrives during a GC session.
    pub fn send_gc(&self, kind: u32, body: Vec<u8>) -> Result<(), SteamError> {
        self.command(Command::SendGc { kind, body })
    }

    /// Fresh cookies for steamcommunity.com. One try; the caller decides whether to repeat it.
    pub async fn web_cookies(&self) -> Result<WebCookies, SteamError> {
        let (reply, answer) = oneshot::channel();
        self.command(Command::WebCookies(reply))?;
        timeout(WEB_COOKIES_TIMEOUT, answer)
            .await
            .map_err(|_| SteamError::TimedOut)?
            // The session ended first and took the request with it.
            .map_err(|_| SteamError::NotLoggedOn)?
    }

    /// Logs off cleanly and waits until the client has ended.
    pub async fn log_off(&self) {
        if self.commands.send(Command::LogOff).is_ok() {
            self.commands.closed().await;
        }
    }

    fn command(&self, command: Command) -> Result<(), SteamError> {
        if !self.is_logged_on() {
            return Err(SteamError::NotLoggedOn);
        }
        self.commands
            .send(command)
            .map_err(|_| SteamError::NotLoggedOn)
    }
}

//! Keeps one account logged on: connects, logs on, and does it again when that is allowed.

use std::sync::Arc;
use std::time::Duration;

use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_clientserver_login::CMsgClientLogonResponse;
use tokio::sync::mpsc;
use tokio::time::{sleep, timeout};

use super::config::{
    BACKOFF_MAX, BACKOFF_MIN, DIRECTORY_ATTEMPTS, LOGON_RETRY_ERESULTS, LOGON_TIMEOUT,
    RELOGIN_ERESULTS, RETRY_DELAY,
};
use super::logon::{Previous, logon_message};
use super::online::{Online, SessionEnd};
use super::{Command, EndReason, LogOnOptions, Shared, SteamEvent};
use crate::gc::GcSession;
use crate::net::{CmConnector, ConnectError, FrameError, Link};
use crate::{EResult, RefreshToken};

/// How one try at connecting and logging on went wrong.
enum LogonFailure {
    Connect(ConnectError),
    /// The CM closed the connection without an answer.
    Dropped,
    NoAnswer,
    Refused(EResult),
    Frame(FrameError),
}

impl From<FrameError> for LogonFailure {
    fn from(error: FrameError) -> Self {
        Self::Frame(error)
    }
}

#[derive(Default)]
struct Backoff(Duration);

impl Backoff {
    fn next(&mut self) -> Duration {
        self.0 = (self.0 * 2).clamp(BACKOFF_MIN, BACKOFF_MAX);
        self.0
    }
}

pub(super) struct Actor {
    connector: Arc<dyn CmConnector>,
    token: RefreshToken,
    auto_relogin: bool,
    commands: mpsc::UnboundedReceiver<Command>,
    shared: Arc<Shared>,
    gc: GcSession,
    previous: Previous,
    backoff: Backoff,
    directory_failures: u32,
}

/// Resolves when asked to log off, or when every handle is gone. Other commands that raced the
/// end of a session are dropped with it.
async fn log_off_requested(commands: &mut mpsc::UnboundedReceiver<Command>) {
    while let Some(command) = commands.recv().await {
        if matches!(command, Command::LogOff) {
            return;
        }
    }
}

impl Actor {
    pub(super) fn new(
        connector: Arc<dyn CmConnector>,
        options: LogOnOptions,
        commands: mpsc::UnboundedReceiver<Command>,
        shared: Arc<Shared>,
    ) -> Self {
        Self {
            connector,
            token: options.refresh_token,
            auto_relogin: options.auto_relogin,
            commands,
            gc: GcSession::new(Arc::clone(&shared)),
            shared,
            previous: Previous::default(),
            backoff: Backoff::default(),
            directory_failures: 0,
        }
    }

    pub(super) async fn run(mut self) {
        let reason = self.run_until_ended().await;
        self.shared.emit(SteamEvent::Ended(reason));
        self.shared.close();
    }

    async fn run_until_ended(&mut self) -> EndReason {
        loop {
            let attempt = log_on_once(&*self.connector, &self.token, &self.previous);
            let logged_on = tokio::select! {
                biased;
                () = log_off_requested(&mut self.commands) => return EndReason::LoggedOff,
                result = attempt => result,
            };
            let delay = match logged_on {
                Ok((link, response)) => {
                    self.backoff = Backoff::default();
                    self.directory_failures = 0;
                    self.previous = Previous::from_response(&response, link.session_id());
                    match self.stay_online(link, &response).await {
                        Ok(delay) => delay,
                        Err(reason) => return reason,
                    }
                }
                Err(failure) => match self.retry_delay(failure) {
                    Ok(delay) => delay,
                    Err(reason) => return reason,
                },
            };
            tokio::select! {
                () = log_off_requested(&mut self.commands) => return EndReason::LoggedOff,
                () = sleep(delay) => {}
            }
        }
    }

    /// Runs the session to its end. `Ok` is how long to wait before logging on again.
    async fn stay_online(
        &mut self,
        link: Link,
        response: &CMsgClientLogonResponse,
    ) -> Result<Duration, EndReason> {
        let online = Online::new(link, &self.token, &self.shared, &mut self.gc);
        let end = online
            .run(&mut self.commands, response.heartbeat_seconds())
            .await;
        {
            let mut status = self.shared.status();
            status.logged_on = false;
            status.playing_blocked = false;
        }
        self.gc.on_steam_lost();
        match end {
            SessionEnd::LoggedOff => Err(EndReason::LoggedOff),
            SessionEnd::Broken(error) => Err(error.into()),
            SessionEnd::Lost(eresult)
                if self.auto_relogin && RELOGIN_ERESULTS.contains(&eresult) =>
            {
                tracing::debug!(%eresult, "lost the Steam session, logging on again");
                self.shared.emit(SteamEvent::Disconnected { eresult });
                Ok(self.backoff.next())
            }
            SessionEnd::Lost(eresult) => Err(EndReason::Refused(eresult)),
        }
    }

    /// How long to wait after a failed try, or why there is no point in another.
    fn retry_delay(&mut self, failure: LogonFailure) -> Result<Duration, EndReason> {
        match failure {
            LogonFailure::Connect(ConnectError::TimedOut) => Ok(Duration::ZERO),
            LogonFailure::Connect(ConnectError::Socket(error)) => {
                tracing::debug!(error, "could not reach a Steam CM");
                Ok(RETRY_DELAY)
            }
            LogonFailure::Connect(error @ ConnectError::Directory(_)) => {
                self.directory_failures += 1;
                if self.directory_failures >= DIRECTORY_ATTEMPTS {
                    return Err(error.into());
                }
                Ok(RETRY_DELAY)
            }
            LogonFailure::Connect(error @ ConnectError::NoServers) => Err(error.into()),
            LogonFailure::Dropped => Ok(RETRY_DELAY),
            LogonFailure::NoAnswer => Ok(self.backoff.next()),
            LogonFailure::Refused(eresult) if LOGON_RETRY_ERESULTS.contains(&eresult) => {
                tracing::debug!(%eresult, "Steam put the logon off");
                Ok(self.backoff.next())
            }
            LogonFailure::Refused(eresult) => Err(EndReason::Refused(eresult)),
            LogonFailure::Frame(error) => Err(error.into()),
        }
    }
}

async fn log_on_once(
    connector: &dyn CmConnector,
    token: &RefreshToken,
    previous: &Previous,
) -> Result<(Link, CMsgClientLogonResponse), LogonFailure> {
    let socket = connector
        .connect(previous.cell_id())
        .await
        .map_err(LogonFailure::Connect)?;
    let mut link = Link::new(socket, Some(token.steam_id()));
    link.send(
        EMsg::k_EMsgClientLogon,
        &logon_message(token, previous),
        Default::default(),
    )?;
    let answered = timeout(LOGON_TIMEOUT, logon_response(&mut link))
        .await
        .map_err(|_| LogonFailure::NoAnswer)?;
    let Some(response) = answered? else {
        connector.avoid(link.endpoint());
        return Err(LogonFailure::Dropped);
    };
    match EResult(response.eresult()) {
        EResult::OK if link.session_id() == 0 => Err(LogonFailure::Refused(EResult::BAD_RESPONSE)),
        EResult::OK => Ok((link, response)),
        refusal => Err(LogonFailure::Refused(refusal)),
    }
}

async fn logon_response(link: &mut Link) -> Result<Option<CMsgClientLogonResponse>, FrameError> {
    while let Some(message) = link.recv().await {
        let message = message?;
        if message.is(EMsg::k_EMsgClientLogOnResponse) {
            return message.decode().map(Some);
        }
    }
    Ok(None)
}

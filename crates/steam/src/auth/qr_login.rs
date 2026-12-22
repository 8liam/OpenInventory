use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use steam_vent_proto_common::protobuf::MessageField;
use steam_vent_proto_steam::steammessages_auth_steamclient::{
    CAuthentication_BeginAuthSessionViaQR_Request, CAuthentication_BeginAuthSessionViaQR_Response,
    CAuthentication_DeviceDetails, CAuthentication_PollAuthSessionStatus_Request,
    CAuthentication_PollAuthSessionStatus_Response, EAuthTokenPlatformType,
};
use tokio::time::{Instant, sleep_until};

use super::AuthError;
use super::config::{
    BEGIN_QR, DEFAULT_POLL_INTERVAL, POLL_STATUS, QR_GAMING_DEVICE_TYPE, QR_OS_TYPE,
};
use super::device;
use super::service::ServiceChannel;
use crate::RefreshToken;
use crate::net::CmConnector;

/// The login of whoever approved the code in the Steam app.
#[derive(Debug, Clone)]
pub struct SignedIn {
    pub account_name: String,
    /// Also says which account it is: see [`RefreshToken::steam_id`].
    pub refresh_token: RefreshToken,
}

#[derive(Debug, Clone)]
pub enum QrEvent {
    /// Steam replaced the challenge. The old code no longer works; show this URL instead.
    ChallengeRefreshed(String),
    /// Someone scanned the code. They still have to approve the sign-in. Sent once.
    Scanned,
    Authenticated(SignedIn),
    TimedOut,
    Failed(AuthError),
}

/// One QR sign-in attempt. It only polls while [`next_event`](Self::next_event) is awaited, and
/// dropping it cancels the attempt.
pub struct QrLogin {
    channel: ServiceChannel,
    client_id: u64,
    request_id: Vec<u8>,
    challenge_url: String,
    poll_interval: Duration,
    login_timeout: Duration,
    polling_since: Option<Instant>,
    next_poll: Option<Instant>,
    scanned: bool,
    finished: bool,
    /// Events from one poll that have not been handed out yet.
    unread: VecDeque<QrEvent>,
}

/// Signing in as a Steam client gives the kind of token a CM logon needs.
fn begin_request(machine_name: String) -> CAuthentication_BeginAuthSessionViaQR_Request {
    CAuthentication_BeginAuthSessionViaQR_Request {
        device_details: MessageField::some(CAuthentication_DeviceDetails {
            device_friendly_name: Some(machine_name),
            platform_type: Some(
                EAuthTokenPlatformType::k_EAuthTokenPlatformType_SteamClient.into(),
            ),
            os_type: Some(QR_OS_TYPE),
            gaming_device_type: Some(QR_GAMING_DEVICE_TYPE),
            ..Default::default()
        }),
        ..Default::default()
    }
}

impl QrLogin {
    /// Asks Steam for a challenge. `login_timeout` counts from the first poll.
    pub async fn begin(
        connector: Arc<dyn CmConnector>,
        login_timeout: Duration,
    ) -> Result<Self, AuthError> {
        let mut channel = ServiceChannel::new(connector);
        let request = begin_request(device::this_machine_name());
        let begun: CAuthentication_BeginAuthSessionViaQR_Response =
            channel.call(BEGIN_QR, &request).await?;
        let poll_interval = Duration::try_from_secs_f32(begun.interval())
            .ok()
            .filter(|interval| !interval.is_zero())
            .unwrap_or(DEFAULT_POLL_INTERVAL);
        Ok(Self {
            channel,
            client_id: begun.client_id(),
            poll_interval,
            login_timeout,
            challenge_url: begun
                .challenge_url
                .filter(|url| !url.is_empty())
                .ok_or(AuthError::NoChallenge)?,
            request_id: begun.request_id.unwrap_or_default(),
            polling_since: None,
            next_poll: None,
            scanned: false,
            finished: false,
            unread: VecDeque::new(),
        })
    }

    /// The URL to show as a QR code. Follows [`QrEvent::ChallengeRefreshed`].
    #[must_use]
    pub fn challenge_url(&self) -> &str {
        &self.challenge_url
    }

    /// Waits for the next thing to happen. `None` after `Authenticated`, `TimedOut` or `Failed`.
    /// A dropped future only loses the poll in flight; call again to go on.
    pub async fn next_event(&mut self) -> Option<QrEvent> {
        loop {
            if let Some(event) = self.unread.pop_front() {
                return Some(event);
            }
            if self.finished {
                return None;
            }
            if let Some(at) = self.next_poll {
                sleep_until(at).await;
            }
            let since = *self.polling_since.get_or_insert_with(Instant::now);
            if since.elapsed() >= self.login_timeout {
                self.finish(QrEvent::TimedOut);
                continue;
            }
            match self.poll().await {
                Ok(status) => self.apply(status),
                Err(error) => self.finish(QrEvent::Failed(error)),
            }
            self.next_poll = Some(Instant::now() + self.poll_interval);
        }
    }

    async fn poll(&mut self) -> Result<CAuthentication_PollAuthSessionStatus_Response, AuthError> {
        let request = CAuthentication_PollAuthSessionStatus_Request {
            client_id: Some(self.client_id),
            request_id: Some(self.request_id.clone()),
            ..Default::default()
        };
        self.channel.call(POLL_STATUS, &request).await
    }

    fn apply(&mut self, status: CAuthentication_PollAuthSessionStatus_Response) {
        if status.new_client_id() != 0 {
            self.client_id = status.new_client_id();
        }
        if status.had_remote_interaction() && !self.scanned {
            self.scanned = true;
            self.unread.push_back(QrEvent::Scanned);
        }
        if !status.new_challenge_url().is_empty() {
            self.challenge_url = status.new_challenge_url().to_owned();
            self.unread
                .push_back(QrEvent::ChallengeRefreshed(self.challenge_url.clone()));
        }
        if let Some(token) = status.refresh_token.filter(|token| !token.is_empty()) {
            self.finish(match RefreshToken::parse(token) {
                Ok(refresh_token) => QrEvent::Authenticated(SignedIn {
                    account_name: status.account_name.unwrap_or_default(),
                    refresh_token,
                }),
                Err(error) => QrEvent::Failed(error.into()),
            });
        }
    }

    fn finish(&mut self, last: QrEvent) {
        self.finished = true;
        self.channel.close();
        self.unread.push_back(last);
    }
}

#[cfg(test)]
mod tests {
    use serde::Deserialize;
    use steam_vent_proto_common::protobuf::Message;

    use super::*;
    use crate::testing::{from_hex, golden};

    #[derive(Deserialize)]
    struct Frames {
        hostname: String,
        frames: Vec<Frame>,
    }

    #[derive(Deserialize)]
    struct Frame {
        name: String,
        hex: String,
    }

    #[test]
    fn describes_this_device_as_steam_session_does() {
        let recorded: Frames = golden(include_str!(
            "../../../../fixtures/golden/steam/frames.json"
        ));
        let frame = recorded
            .frames
            .iter()
            .find(|frame| frame.name == "qr begin")
            .unwrap();
        let request = begin_request(device::machine_name(&recorded.hostname));
        assert!(from_hex(&frame.hex).ends_with(&request.write_to_bytes().unwrap()));
        assert!(!request.write_to_bytes().unwrap().is_empty());
    }
}

//! Logging on, and what to do when Steam ends the connection.

use std::sync::Arc;
use std::time::Duration;

use oi_core::storage::config::storage_limits::THROTTLE_COOLDOWN;
use oi_core::storage::config::{
    LOGIN_THROTTLED_ERESULTS, LOGIN_THROTTLED_MESSAGE, SESSION_REPLACED_ERESULT,
    SESSION_REPLACED_MESSAGE, TOKEN_REJECTED_ERESULTS,
};
use oi_core::storage::types::AuthState;
use tokio::time::Instant;

use super::super::config::message;
use super::actor::{Actor, Phase};
use super::connection::{Connection, backoff};
use super::context::Live;
use crate::{EndReason, LogOnOptions, RefreshToken, SteamClient, blocking};

const SECONDS_PER_MINUTE: u64 = 60;
const SHORT_DELAY_LIMIT_SECONDS: u64 = 120;

/// "8s" for short waits, "15 min" for long ones.
fn format_delay(delay: Duration) -> String {
    let seconds = (delay + Duration::from_millis(500)).as_secs();
    if seconds < SHORT_DELAY_LIMIT_SECONDS {
        format!("{seconds}s")
    } else {
        let minutes = (seconds + SECONDS_PER_MINUTE / 2) / SECONDS_PER_MINUTE;
        format!("{minutes} min")
    }
}

impl Actor {
    pub(super) fn connect(&mut self) {
        let token = match RefreshToken::parse(self.session.refresh_token.clone()) {
            Ok(token) => token,
            Err(error) => {
                self.phase = Phase::Stopped;
                return self.show_rejected(&error.to_string());
            }
        };
        self.show_connecting(message::CONNECTING_TO_STEAM.to_owned());
        let (client, events) = SteamClient::log_on(
            Arc::clone(&self.context.connector),
            LogOnOptions {
                refresh_token: token,
                auto_relogin: true,
            },
        );
        let live = Arc::new(Live::new(client, self.session.display_name.clone()));
        self.context.set_live(Some(Arc::clone(&live)));
        self.phase = Phase::Online(Box::new(Connection::new(live, events)));
    }

    /// A restart during a throttle would log in early and extend it, so honour the remembered
    /// cooldown.
    pub(super) async fn connect_after_cooldown(&mut self) {
        let until = self.context.cooldown_until().await;
        let remaining = until.saturating_sub((self.context.now)());
        match u64::try_from(remaining) {
            Ok(remaining) if remaining > 0 => {
                self.wait_to_connect(LOGIN_THROTTLED_MESSAGE, Duration::from_millis(remaining));
            }
            _ => self.connect(),
        }
    }

    fn wait_to_connect(&mut self, reason: &str, delay: Duration) {
        self.show_connecting(format!("{reason} Retrying in {}…", format_delay(delay)));
        self.phase = Phase::Waiting(Instant::now() + delay);
    }

    fn show_connecting(&self, detail: String) {
        self.context
            .snapshot
            .set_auth(AuthState::Connecting { detail });
    }

    fn show_error(&self, message: String) {
        self.context.snapshot.reset();
        self.context.snapshot.set_auth(AuthState::Error { message });
    }

    fn show_rejected(&self, reason: &str) {
        self.show_error(format!(
            "Steam rejected the saved login ({reason}). Sign in again."
        ));
    }

    pub(super) async fn on_logged_on(&mut self) {
        self.reconnect_attempts = 0;
        self.context.remember_cooldown(0).await;
    }

    pub(super) async fn on_persona_name(&mut self, name: &str) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        if self.session.display_name.as_deref() != Some(name) {
            self.session.display_name = Some(name.to_owned());
            let file = self.context.session_file.clone();
            let session = self.session.clone();
            match blocking::run(move || file.save(&session)).await {
                Ok(Ok(())) => {}
                Ok(Err(error)) => tracing::warn!(%error, "could not save the account name"),
                Err(error) => tracing::warn!(%error, "could not save the account name"),
            }
        }
        if let Phase::Online(connection) = &self.phase {
            let live = connection.live();
            live.set_display_name(name.to_owned());
            if live.is_synced() {
                self.context.snapshot.set_auth(live.ready());
            }
        }
    }

    /// The client gave up, so the connection is gone. What happens next depends on why.
    pub(super) async fn on_ended(&mut self, reason: EndReason) {
        let code = reason.eresult().map(|eresult| eresult.code());
        let is_one_of = |codes: &[i32]| code.is_some_and(|code| codes.contains(&code));
        if is_one_of(&TOKEN_REJECTED_ERESULTS) {
            self.forget_connection().await;
            if let Err(error) = self.context.clear_session().await {
                tracing::error!(%error, "could not delete a rejected login");
            }
            self.show_rejected(&reason.to_string());
        } else if code == Some(SESSION_REPLACED_ERESULT) {
            // Retrying would just kick the other client back and the two would fight forever.
            self.forget_connection().await;
            self.show_error(SESSION_REPLACED_MESSAGE.to_owned());
        } else if is_one_of(&LOGIN_THROTTLED_ERESULTS) {
            // Remembered, so a restart doesn't log in early.
            self.close_connection().await;
            let cooldown = i64::try_from(THROTTLE_COOLDOWN.as_millis()).unwrap_or(i64::MAX);
            let until = (self.context.now)().saturating_add(cooldown);
            self.context.remember_cooldown(until).await;
            self.wait_to_connect(LOGIN_THROTTLED_MESSAGE, THROTTLE_COOLDOWN);
        } else {
            // Everything else (network, "logged in elsewhere") keeps the token and retries.
            self.close_connection().await;
            let delay = backoff(self.reconnect_attempts);
            self.reconnect_attempts += 1;
            self.wait_to_connect(&format!("Steam connection lost ({reason})."), delay);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn delays_read_as_seconds_below_two_minutes_and_minutes_from_there() {
        let shown = |millis| format_delay(Duration::from_millis(millis));
        assert_eq!(shown(2_000), "2s");
        assert_eq!(shown(1_499), "1s");
        assert_eq!(shown(1_500), "2s");
        assert_eq!(shown(119_400), "119s");
        assert_eq!(shown(119_500), "2 min");
        assert_eq!(shown(149_000), "2 min");
        assert_eq!(shown(150_000), "3 min");
        assert_eq!(shown(15 * 60_000), "15 min");
    }
}

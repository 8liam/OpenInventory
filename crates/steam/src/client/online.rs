//! One session, from the logon answer until Steam or the caller ends it.

use std::sync::Arc;
use std::time::Duration;

use steam_vent_proto_common::protobuf::{Enum, Message};
use steam_vent_proto_csgo::gcsystemmsgs::EGCBaseClientMsg::k_EMsgGCClientHello;
use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_base::CMsgProtoBufHeader;
use steam_vent_proto_steam::steammessages_clientserver::{
    CMsgClientGamesPlayed, cmsg_client_games_played::GamePlayed,
};
use steam_vent_proto_steam::steammessages_clientserver_2::{
    CMsgClientPlayingSessionState, CMsgGCClient,
};
use steam_vent_proto_steam::steammessages_clientserver_login::{
    CMsgClientAccountInfo, CMsgClientHeartBeat, CMsgClientLogOff, CMsgClientLoggedOff,
};
use tokio::sync::mpsc;
use tokio::time::{Instant, MissedTickBehavior, interval_at, sleep_until, timeout};

use super::config::LOGOFF_TIMEOUT;
use super::cookies::CookieJar;
use super::{Command, Shared, SteamEvent};
use crate::gc::{CS2_APP_ID, GcSession, hello_message};
use crate::net::{FrameError, Link, NO_JOB, NetMessage, PROTO_MASK, encode_frame};
use crate::{EResult, RefreshToken};

pub(super) enum SessionEnd {
    LoggedOff,
    Lost(EResult),
    Broken(FrameError),
}

impl From<FrameError> for SessionEnd {
    fn from(error: FrameError) -> Self {
        Self::Broken(error)
    }
}

pub(super) struct Online<'a> {
    link: Link,
    shared: &'a Arc<Shared>,
    gc: &'a mut GcSession,
    cookies: CookieJar<'a>,
    persona_name: Option<String>,
}

/// Resolves at the time of the next hello, or never.
async fn hello_due(at: Option<Instant>) {
    match at {
        Some(at) => sleep_until(at).await,
        None => std::future::pending().await,
    }
}

impl<'a> Online<'a> {
    pub(super) fn new(
        link: Link,
        token: &'a RefreshToken,
        shared: &'a Arc<Shared>,
        gc: &'a mut GcSession,
    ) -> Self {
        Self {
            link,
            shared,
            gc,
            cookies: CookieJar::new(token),
            persona_name: None,
        }
    }

    pub(super) async fn run(
        mut self,
        commands: &mut mpsc::UnboundedReceiver<Command>,
        heartbeat_seconds: i32,
    ) -> SessionEnd {
        self.shared.status().logged_on = true;
        self.shared.emit(SteamEvent::LoggedOn);
        // At least a second, in case Steam sends nothing usable.
        let period = Duration::from_secs(heartbeat_seconds.max(1).unsigned_abs().into());
        let mut heartbeat = interval_at(Instant::now() + period, period);
        heartbeat.set_missed_tick_behavior(MissedTickBehavior::Delay);
        loop {
            let step = tokio::select! {
                message = self.link.recv() => match message {
                    Some(Ok(message)) => self.receive(&message),
                    Some(Err(error)) => Err(error.into()),
                    None => Err(SessionEnd::Lost(EResult::NO_CONNECTION)),
                },
                command = commands.recv() => match command {
                    Some(Command::LogOff) | None => return self.log_off().await,
                    Some(command) => self.execute(command).map_err(SessionEnd::from),
                },
                _ = heartbeat.tick() => self.send(
                    EMsg::k_EMsgClientHeartBeat,
                    &CMsgClientHeartBeat::new(),
                ),
                () = hello_due(self.gc.next_hello()) => self.say_hello(),
            };
            if let Err(end) = step {
                return end;
            }
        }
    }

    fn send(&self, kind: EMsg, body: &impl Message) -> Result<(), SessionEnd> {
        Ok(self.link.send(kind, body, CMsgProtoBufHeader::new())?)
    }

    async fn log_off(mut self) -> SessionEnd {
        if let Err(end) = self.send(EMsg::k_EMsgClientLogOff, &CMsgClientLogOff::new()) {
            return end;
        }
        // Steam confirms with a message, a closed connection or both.
        let confirmed = async {
            while let Some(message) = self.link.recv().await {
                if message.is_ok_and(|message| message.is(EMsg::k_EMsgClientLoggedOff)) {
                    break;
                }
            }
        };
        if timeout(LOGOFF_TIMEOUT, confirmed).await.is_err() {
            tracing::debug!("Steam did not confirm the logoff");
        }
        SessionEnd::LoggedOff
    }

    fn execute(&mut self, command: Command) -> Result<(), FrameError> {
        match command {
            Command::SetPlaying(playing) => {
                let games = playing.then(|| GamePlayed {
                    game_id: Some(CS2_APP_ID.into()),
                    ..Default::default()
                });
                let message = CMsgClientGamesPlayed {
                    games_played: games.into_iter().collect(),
                    ..Default::default()
                };
                self.link.send(
                    EMsg::k_EMsgClientGamesPlayedWithDataBlob,
                    &message,
                    CMsgProtoBufHeader::new(),
                )?;
                self.gc.set_playing(playing);
                Ok(())
            }
            Command::SendGc { kind, body } => self.send_gc(kind, &body),
            Command::WebCookies(reply) => self.cookies.request(&self.link, reply),
            // Handled by `run`, which has to stop.
            Command::LogOff => Ok(()),
        }
    }

    fn say_hello(&mut self) -> Result<(), SessionEnd> {
        let body = hello_message().write_to_bytes().map_err(FrameError::from)?;
        self.send_gc(k_EMsgGCClientHello.value().cast_unsigned(), &body)?;
        self.gc.on_hello_sent();
        Ok(())
    }

    /// GC messages are frames of their own inside a Steam message.
    fn send_gc(&self, kind: u32, body: &[u8]) -> Result<(), FrameError> {
        let header = CMsgProtoBufHeader {
            jobid_source: Some(NO_JOB),
            ..Default::default()
        };
        let message = CMsgGCClient {
            appid: Some(CS2_APP_ID),
            msgtype: Some(kind | PROTO_MASK),
            payload: Some(encode_frame(kind, &header, body)?),
            ..Default::default()
        };
        let routing = CMsgProtoBufHeader {
            routing_appid: Some(CS2_APP_ID),
            ..Default::default()
        };
        self.link.send(EMsg::k_EMsgClientToGC, &message, routing)
    }

    fn receive(&mut self, message: &NetMessage) -> Result<(), SessionEnd> {
        if self.cookies.answer(message) {
            return Ok(());
        }
        if message.is(EMsg::k_EMsgClientLoggedOff) {
            let logged_off: CMsgClientLoggedOff = message.decode()?;
            return Err(SessionEnd::Lost(EResult(logged_off.eresult())));
        }
        if message.is(EMsg::k_EMsgClientAccountInfo) {
            let info: CMsgClientAccountInfo = message.decode()?;
            // Steam sends this twice on logon.
            if info.persona_name.is_some() && info.persona_name != self.persona_name {
                self.persona_name.clone_from(&info.persona_name);
                self.shared
                    .emit(SteamEvent::PersonaName(info.persona_name().to_owned()));
            }
        } else if message.is(EMsg::k_EMsgClientPlayingSessionState) {
            let state: CMsgClientPlayingSessionState = message.decode()?;
            let blocked = state.playing_blocked();
            self.shared.status().playing_blocked = blocked;
            self.shared.emit(SteamEvent::PlayingState {
                blocked,
                app_id: state.playing_app(),
            });
        } else if message.is(EMsg::k_EMsgClientFromGC) {
            self.receive_gc(&message.decode()?)?;
        }
        Ok(())
    }

    fn receive_gc(&mut self, message: &CMsgGCClient) -> Result<(), FrameError> {
        if message.appid() != CS2_APP_ID {
            return Ok(());
        }
        let (kind, body) = gc_body(message)?;
        self.gc.receive(kind, body);
        Ok(())
    }
}

/// Length of the header on GC messages that are not protobufs.
const GC_STRUCT_HEADER: usize = 18;

/// The message number without the protobuf mark, and the payload without its header.
fn gc_body(message: &CMsgGCClient) -> Result<(u32, &[u8]), FrameError> {
    let kind = message.msgtype() & !PROTO_MASK;
    let payload = message.payload();
    let start = if message.msgtype() & PROTO_MASK == 0 {
        GC_STRUCT_HEADER
    } else {
        let length = payload.get(4..8).and_then(|bytes| bytes.first_chunk::<4>());
        let length = length.ok_or(FrameError::Truncated)?;
        usize::try_from(u32::from_le_bytes(*length))
            .ok()
            .and_then(|length| length.checked_add(8))
            .ok_or(FrameError::Truncated)?
    };
    Ok((kind, payload.get(start..).ok_or(FrameError::Truncated)?))
}

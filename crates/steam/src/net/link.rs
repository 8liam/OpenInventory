use std::collections::VecDeque;

use steam_vent_proto_common::protobuf::{Enum, Message};
use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_base::CMsgProtoBufHeader;

use super::{CmSocket, FrameError, NO_JOB, NetMessage, encode_frame};
use crate::SteamId;

/// A connection to one CM: puts our session in outgoing headers and unpacks `Multi` frames.
pub(crate) struct Link {
    socket: CmSocket,
    /// Messages unpacked from a `Multi` that nobody has read yet.
    unread: VecDeque<NetMessage>,
    steam_id: u64,
    session_id: i32,
}

impl Link {
    /// `steam_id` is the account about to log on, or `None` before anyone has signed in.
    pub(crate) fn new(socket: CmSocket, steam_id: Option<SteamId>) -> Self {
        Self {
            socket,
            unread: VecDeque::new(),
            steam_id: steam_id.map_or(0, SteamId::get),
            session_id: 0,
        }
    }

    pub(crate) fn endpoint(&self) -> &str {
        &self.socket.endpoint
    }

    pub(crate) fn session_id(&self) -> i32 {
        self.session_id
    }

    /// Sends a message that belongs to our session. A closed connection is not an error here:
    /// `recv` reports it.
    pub(crate) fn send(
        &self,
        kind: EMsg,
        body: &impl Message,
        header: CMsgProtoBufHeader,
    ) -> Result<(), FrameError> {
        let header = CMsgProtoBufHeader {
            steamid: Some(self.steam_id),
            client_sessionid: Some(self.session_id),
            jobid_source: Some(header.jobid_source.unwrap_or(NO_JOB)),
            jobid_target: Some(header.jobid_target.unwrap_or(NO_JOB)),
            ..header
        };
        self.send_as(kind, body, &header)
    }

    /// Sends a message with exactly this header, for messages from outside a session.
    pub(crate) fn send_as(
        &self,
        kind: EMsg,
        body: &impl Message,
        header: &CMsgProtoBufHeader,
    ) -> Result<(), FrameError> {
        let frame = encode_frame(
            kind.value().cast_unsigned(),
            header,
            &body.write_to_bytes()?,
        )?;
        if self.socket.outgoing.send(frame).is_err() {
            tracing::debug!(?kind, "dropped a message, the Steam connection is closed");
        }
        Ok(())
    }

    /// The next message, or `None` once the connection has closed. Dropping the future loses nothing.
    pub(crate) async fn recv(&mut self) -> Option<Result<NetMessage, FrameError>> {
        loop {
            let message = match self.unread.pop_front() {
                Some(message) => message,
                None => match NetMessage::parse(&self.socket.incoming.recv().await?) {
                    Ok(message) => message,
                    Err(error) => return Some(Err(error)),
                },
            };
            if !message.is(EMsg::k_EMsgMulti) {
                self.join_session(&message.header);
                return Some(Ok(message));
            }
            match message.unpack() {
                // The parts go before anything already waiting, so order survives nesting.
                Ok(parts) => parts
                    .into_iter()
                    .rev()
                    .for_each(|part| self.unread.push_front(part)),
                Err(error) => return Some(Err(error)),
            }
        }
    }

    /// Steam names our session in the header of what it sends, starting with the logon response.
    fn join_session(&mut self, header: &CMsgProtoBufHeader) {
        if header.steamid() != 0 && header.client_sessionid() != 0 {
            self.steam_id = header.steamid();
            self.session_id = header.client_sessionid();
        }
    }
}

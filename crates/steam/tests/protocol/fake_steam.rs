//! The other side of the wire. It packs and reads frames with its own code, so a mistake in the
//! crate's framing cannot cancel itself out.
#![allow(
    dead_code,
    reason = "two test programs share this, and each uses a part of it"
)]

use std::collections::VecDeque;
use std::io::Write;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use flate2::Compression;
use flate2::write::GzEncoder;
use oi_steam::net::{BoxFuture, CmConnector, CmSocket, ConnectError};
use oi_steam::{LogOnOptions, SteamClient, SteamEvent};
use steam_vent_proto_common::protobuf::{Enum, Message};
use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_base::{CMsgMulti, CMsgProtoBufHeader};
use steam_vent_proto_steam::steammessages_clientserver_2::CMsgGCClient;
use steam_vent_proto_steam::steammessages_clientserver_login::CMsgClientLogonResponse;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio::time::timeout;

use crate::goldens::{RECORDED, refresh_token};

const PROTO_MASK: u32 = 0x8000_0000;
/// Longer than any wait in the crate. Time is paused in tests, so it costs nothing.
const PATIENCE: Duration = Duration::from_secs(300);

pub struct Frame {
    pub kind: u32,
    pub header: CMsgProtoBufHeader,
    pub body: Vec<u8>,
}

impl Frame {
    pub fn parse(bytes: &[u8]) -> Self {
        let kind = u32::from_le_bytes(bytes[..4].try_into().unwrap());
        assert!(kind & PROTO_MASK != 0, "not a protobuf frame");
        let end = 8 + u32::from_le_bytes(bytes[4..8].try_into().unwrap()) as usize;
        Self {
            kind: kind & !PROTO_MASK,
            header: CMsgProtoBufHeader::parse_from_bytes(&bytes[8..end]).unwrap(),
            body: bytes[end..].to_vec(),
        }
    }

    pub fn new(kind: EMsg, header: CMsgProtoBufHeader, body: &impl Message) -> Self {
        let kind = kind.value().cast_unsigned();
        Self {
            kind,
            header,
            body: body.write_to_bytes().unwrap(),
        }
    }

    pub fn encode(&self) -> Vec<u8> {
        let header = self.header.write_to_bytes().unwrap();
        let length = u32::try_from(header.len()).unwrap();
        [
            &(self.kind | PROTO_MASK).to_le_bytes()[..],
            &length.to_le_bytes(),
            &header,
            &self.body,
        ]
        .concat()
    }

    pub fn is(&self, kind: EMsg) -> bool {
        self.kind == kind.value().cast_unsigned()
    }

    #[track_caller]
    pub fn decode<M: Message>(&self) -> M {
        M::parse_from_bytes(&self.body).unwrap()
    }

    /// The same message, apart from the job number, which every client counts in its own way.
    #[track_caller]
    pub fn assert_same(&self, expected: &Self) {
        let without_job = |frame: &Self| {
            let mut header = frame.header.clone();
            header.jobid_source = None;
            header
        };
        assert_eq!(self.kind, expected.kind);
        assert_eq!(without_job(self), without_job(expected));
        assert_eq!(self.body, expected.body);
    }
}

/// Several frames in one, zipped or not.
pub fn multi(frames: &[Frame], zipped: bool) -> Frame {
    let mut packed = Vec::new();
    for frame in frames {
        let bytes = frame.encode();
        packed.extend_from_slice(&u32::try_from(bytes.len()).unwrap().to_le_bytes());
        packed.extend_from_slice(&bytes);
    }
    let mut message = CMsgMulti::new();
    if zipped {
        message.set_size_unzipped(packed.len().try_into().unwrap());
        let mut zip = GzEncoder::new(Vec::new(), Compression::default());
        zip.write_all(&packed).unwrap();
        packed = zip.finish().unwrap();
    }
    message.set_message_body(packed);
    Frame::new(EMsg::k_EMsgMulti, CMsgProtoBufHeader::new(), &message)
}

pub fn session_header() -> CMsgProtoBufHeader {
    CMsgProtoBufHeader {
        steamid: Some(RECORDED.steam_id.parse().unwrap()),
        client_sessionid: Some(RECORDED.session_id),
        ..Default::default()
    }
}

/// Heartbeats every 9 seconds, and the values the recorded second logon hands back.
pub fn logon_response(eresult: i32) -> Frame {
    let body = CMsgClientLogonResponse {
        eresult: Some(eresult),
        heartbeat_seconds: Some(9),
        cell_id: Some(52),
        client_instance_id: Some(987_654_321),
        ..Default::default()
    };
    Frame::new(EMsg::k_EMsgClientLogOnResponse, session_header(), &body)
}

/// One accepted connection, seen from the CM.
pub struct Cm(CmSocket);

impl Cm {
    pub fn send(&self, frame: &Frame) {
        self.0.outgoing.send(frame.encode()).unwrap();
    }

    pub fn send_raw(&self, bytes: Vec<u8>) {
        self.0.outgoing.send(bytes).unwrap();
    }

    pub fn send_message(&self, kind: EMsg, body: &impl Message) {
        self.send(&Frame::new(kind, session_header(), body));
    }

    pub fn send_gc(&self, app_id: u32, kind: u32, body: Vec<u8>) {
        let inner = Frame {
            kind,
            header: CMsgProtoBufHeader::new(),
            body,
        };
        let message = CMsgGCClient {
            appid: Some(app_id),
            msgtype: Some(kind | PROTO_MASK),
            payload: Some(inner.encode()),
            ..Default::default()
        };
        self.send_message(EMsg::k_EMsgClientFromGC, &message);
    }

    /// `None` once the client has hung up.
    pub async fn try_next(&mut self) -> Option<Frame> {
        let received = timeout(PATIENCE, self.0.incoming.recv()).await;
        received
            .expect("the client went quiet")
            .map(|bytes| Frame::parse(&bytes))
    }

    /// The next frame, heartbeats included.
    pub async fn next(&mut self) -> Frame {
        self.try_next().await.expect("the client hung up")
    }

    /// The next frame that is not a heartbeat.
    pub async fn next_message(&mut self) -> Frame {
        let message = async {
            loop {
                let frame = self.next().await;
                if !frame.is(EMsg::k_EMsgClientHeartBeat) {
                    return frame;
                }
            }
        };
        timeout(PATIENCE, message)
            .await
            .expect("nothing but heartbeats came")
    }

    /// The next message for the GC, without its envelope.
    pub async fn next_gc(&mut self) -> Frame {
        loop {
            let frame = self.next_message().await;
            if frame.is(EMsg::k_EMsgClientToGC) {
                return Frame::parse(frame.decode::<CMsgGCClient>().payload());
            }
        }
    }

    pub async fn accept_logon(&mut self) -> Frame {
        let logon = self.next().await;
        assert!(logon.is(EMsg::k_EMsgClientLogon));
        self.send(&logon_response(1));
        logon
    }
}

/// Hands a [`Cm`] to the test for every connection the crate opens.
pub struct FakeSteam {
    accepted: UnboundedSender<Cm>,
    failures: Mutex<VecDeque<ConnectError>>,
    pub cell_ids: Mutex<Vec<u32>>,
    pub avoided: Mutex<Vec<String>>,
}

pub struct Accepting(UnboundedReceiver<Cm>);

impl Accepting {
    pub async fn next(&mut self) -> Cm {
        timeout(PATIENCE, self.0.recv())
            .await
            .expect("nobody connected")
            .unwrap()
    }

    /// Waits as long as it takes; `None` when nobody can connect any more.
    pub async fn next_ever(&mut self) -> Option<Cm> {
        self.0.recv().await
    }

    pub fn is_idle(&self) -> bool {
        self.0.is_empty()
    }
}

impl FakeSteam {
    pub fn new(failures: impl IntoIterator<Item = ConnectError>) -> (Arc<Self>, Accepting) {
        let (accepted, connections) = unbounded_channel();
        let steam = Self {
            accepted,
            failures: Mutex::new(failures.into_iter().collect()),
            cell_ids: Mutex::default(),
            avoided: Mutex::default(),
        };
        (Arc::new(steam), Accepting(connections))
    }
}

impl CmConnector for FakeSteam {
    fn connect(&self, cell_id: u32) -> BoxFuture<'_, Result<CmSocket, ConnectError>> {
        Box::pin(async move {
            self.cell_ids.lock().unwrap().push(cell_id);
            if let Some(failure) = self.failures.lock().unwrap().pop_front() {
                return Err(failure);
            }
            let number = self.cell_ids.lock().unwrap().len();
            let (near, far) = CmSocket::pair(format!("cm{number}"));
            self.accepted.send(Cm(far)).unwrap();
            Ok(near)
        })
    }

    fn avoid(&self, endpoint: &str) {
        self.avoided.lock().unwrap().push(endpoint.to_owned());
    }
}

pub struct Events(pub UnboundedReceiver<SteamEvent>);

impl Events {
    pub async fn try_next(&mut self) -> Option<SteamEvent> {
        timeout(PATIENCE, self.0.recv())
            .await
            .expect("no event came")
    }

    pub async fn next(&mut self) -> SteamEvent {
        self.try_next().await.expect("the client has ended")
    }

    /// Whether nothing has been sent that was not read, after letting the client catch up.
    pub async fn is_quiet(&mut self) -> bool {
        tokio::time::sleep(Duration::from_millis(1)).await;
        self.0.is_empty()
    }
}

pub fn start(steam: &Arc<FakeSteam>, auto_relogin: bool) -> (SteamClient, Events) {
    let options = LogOnOptions {
        refresh_token: refresh_token(),
        auto_relogin,
    };
    let (client, events) = SteamClient::log_on(Arc::clone(steam) as _, options);
    (client, Events(events))
}

pub struct Session {
    pub client: SteamClient,
    pub events: Events,
    pub cm: Cm,
    pub accepting: Accepting,
}

/// A client that has just logged on.
pub async fn logged_on() -> Session {
    let (steam, mut accepting) = FakeSteam::new([]);
    let (client, mut events) = start(&steam, true);
    let mut cm = accepting.next().await;
    cm.accept_logon().await;
    assert!(matches!(events.next().await, SteamEvent::LoggedOn));
    Session {
        client,
        events,
        cm,
        accepting,
    }
}

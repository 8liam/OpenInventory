//! A Steam and a Game Coordinator that act by themselves and write down what they were asked.
//! Tests change the rules to make them misbehave.

use std::collections::{HashSet, VecDeque};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use steam_vent_proto_common::protobuf::{Enum, Message};
use steam_vent_proto_csgo::econ_gcmessages::{
    CMsgCasketItem, CMsgGCItemCustomizationNotification, EGCItemMsg,
};
use steam_vent_proto_csgo::gcsdk_gcmessages::cmsg_socache_subscribed::SubscribedType;
use steam_vent_proto_csgo::gcsdk_gcmessages::{
    CMsgClientWelcome, CMsgConnectionStatus, CMsgSOCacheSubscribed, CMsgSOSingleObject,
    GCConnectionStatus,
};
use steam_vent_proto_csgo::gcsystemmsgs::{EGCBaseClientMsg, ESOMsg};
use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_auth_steamclient::CAuthentication_AccessToken_GenerateForApp_Response;
use steam_vent_proto_steam::steammessages_clientserver::CMsgClientGamesPlayed;
use steam_vent_proto_steam::steammessages_clientserver_2::{
    CMsgClientPlayingSessionState, CMsgGCClient,
};
use steam_vent_proto_steam::steammessages_clientserver_login::{
    CMsgClientAccountInfo, CMsgClientLoggedOff,
};
use tokio::sync::mpsc;
use tokio::time::sleep;

use crate::fake_steam::{Accepting, Cm, FakeSteam, Frame, logon_response, session_header};
use crate::goldens::RECORDED;
use crate::items::{Item, encode};

const CS2: u32 = 730;
pub const LOADED: u32 = 1012;
pub const TOO_FULL: u32 = 1011;
const ADDED: u32 = 1013;
const REMOVED: u32 = 1014;
const UNLOCKED: u32 = 1007;
/// The service call that buys the token of the Steam Community cookies.
const WEB_TOKEN_METHOD: &str = "Authentication.GenerateAccessTokenForApp#1";

/// What becomes of one add or remove.
#[derive(Clone, Copy)]
pub enum Move {
    Confirmed,
    Refused(u32),
    /// It happens, but no notice comes.
    Unconfirmed,
}

pub struct Rules {
    /// Answers to the coming logons; accepted once there are none left.
    pub logons: VecDeque<i32>,
    /// Off keeps a logon waiting until `accept_logon`.
    pub answers_logons: bool,
    pub welcomes: bool,
    /// Answers to the coming moves; confirmed once there are none left.
    pub moves: VecDeque<Move>,
    /// Whether a unit's new count is sent after a move.
    pub counts: bool,
    pub loads: bool,
    pub renames: bool,
    pub activates: bool,
    pub offers: bool,
}

struct State {
    items: Vec<Item>,
    /// The items the client has been told about.
    known: HashSet<u64>,
    rules: Rules,
    log: Vec<String>,
    connection: Option<mpsc::UnboundedSender<Line>>,
    next_offer_id: u64,
}

enum Line {
    Steam(EMsg, Vec<u8>),
    HangUp,
}

#[derive(Clone)]
pub struct Coordinator(Arc<Mutex<State>>);

impl Coordinator {
    pub fn start(items: Vec<Item>) -> (Arc<FakeSteam>, Self) {
        let (steam, accepting) = FakeSteam::new([]);
        let coordinator = Self(Arc::new(Mutex::new(State {
            items,
            known: HashSet::new(),
            rules: Rules {
                logons: VecDeque::new(),
                answers_logons: true,
                welcomes: true,
                moves: VecDeque::new(),
                counts: true,
                loads: true,
                renames: true,
                activates: true,
                offers: true,
            },
            log: Vec::new(),
            connection: None,
            next_offer_id: 9_000,
        })));
        tokio::spawn(coordinator.clone().serve(accepting));
        (steam, coordinator)
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap()
    }

    pub fn rules(&self, change: impl FnOnce(&mut Rules)) {
        change(&mut self.state().rules);
    }

    /// Changes what is held, without telling the client.
    pub fn items(&self, change: impl FnOnce(&mut Vec<Item>)) {
        change(&mut self.state().items);
    }

    /// Everything asked for since the last call.
    pub fn take_log(&self) -> Vec<String> {
        std::mem::take(&mut self.state().log)
    }

    /// How often something that starts like this was asked for since the last `take_log`.
    pub fn count(&self, start: &str) -> usize {
        let state = self.state();
        let same = state.log.iter().filter(|entry| entry.starts_with(start));
        same.count()
    }

    /// Waits until something that starts like this has been asked for.
    pub async fn until_asked(&self, start: &str) {
        for _ in 0..20_000 {
            if self.count(start) > 0 {
                return;
            }
            sleep(Duration::from_millis(50)).await;
        }
        panic!("nobody asked for {start}");
    }

    fn steam(&self, kind: EMsg, body: &impl Message) {
        let line = Line::Steam(kind, body.write_to_bytes().unwrap());
        let state = self.state();
        state.connection.as_ref().unwrap().send(line).unwrap();
    }

    pub fn hang_up(&self) {
        let state = self.state();
        state
            .connection
            .as_ref()
            .unwrap()
            .send(Line::HangUp)
            .unwrap();
    }

    /// Ends the CS2 session and leaves the account logged on, as when Valve restarts the GC.
    pub fn end_session(&self) {
        let status = GCConnectionStatus::GCConnectionStatus_NO_SESSION;
        let message = CMsgConnectionStatus {
            status: Some(status.into()),
            ..Default::default()
        };
        let kind = EGCBaseClientMsg::k_EMsgGCClientConnectionStatus.value();
        self.gc_message(kind.cast_unsigned(), &message);
    }

    /// Lets in the logon that `answers_logons` kept waiting.
    pub fn accept_logon(&self) {
        let accepted = Line::Steam(EMsg::k_EMsgClientLogOnResponse, logon_response(1).body);
        let state = self.state();
        state.connection.as_ref().unwrap().send(accepted).unwrap();
    }

    pub fn log_off(&self, eresult: i32) {
        let message = CMsgClientLoggedOff {
            eresult: Some(eresult),
            ..Default::default()
        };
        self.steam(EMsg::k_EMsgClientLoggedOff, &message);
    }

    pub fn play_elsewhere(&self, blocked: bool) {
        let message = CMsgClientPlayingSessionState {
            playing_blocked: Some(blocked),
            playing_app: Some(CS2),
            ..Default::default()
        };
        self.steam(EMsg::k_EMsgClientPlayingSessionState, &message);
    }

    pub fn persona_name(&self, name: &str) {
        let message = CMsgClientAccountInfo {
            persona_name: Some(name.into()),
            ..Default::default()
        };
        self.steam(EMsg::k_EMsgClientAccountInfo, &message);
    }

    pub fn gc_message(&self, kind: u32, body: &impl Message) {
        let inner = Frame {
            kind,
            header: Default::default(),
            body: body.write_to_bytes().unwrap(),
        };
        let message = CMsgGCClient {
            appid: Some(CS2),
            msgtype: Some(kind | 0x8000_0000),
            payload: Some(inner.encode()),
            ..Default::default()
        };
        self.steam(EMsg::k_EMsgClientFromGC, &message);
    }

    async fn serve(self, mut accepting: Accepting) {
        while let Some(cm) = accepting.next_ever().await {
            let (line, lines) = mpsc::unbounded_channel();
            self.state().connection = Some(line);
            tokio::spawn(self.clone().talk(cm, lines));
        }
    }

    async fn talk(self, mut cm: Cm, mut lines: mpsc::UnboundedReceiver<Line>) {
        loop {
            tokio::select! {
                biased;
                line = lines.recv() => match line {
                    Some(Line::Steam(kind, body)) => cm.send(&Frame {
                        kind: kind.value().cast_unsigned(),
                        header: crate::fake_steam::session_header(),
                        body,
                    }),
                    Some(Line::HangUp) | None => return,
                },
                frame = cm.try_next() => match frame {
                    Some(frame) => self.answer(&cm, &frame),
                    None => return,
                },
            }
        }
    }

    fn note(&self, entry: impl Into<String>) {
        self.state().log.push(entry.into());
    }

    fn answer(&self, cm: &Cm, frame: &Frame) {
        if frame.is(EMsg::k_EMsgClientLogon) {
            self.note("logon");
            if !self.state().rules.answers_logons {
                return;
            }
            let eresult = self.state().rules.logons.pop_front().unwrap_or(1);
            cm.send(&logon_response(eresult));
        } else if frame.is(EMsg::k_EMsgClientLogOff) {
            self.note("logoff");
            self.log_off(1);
        } else if frame.is(EMsg::k_EMsgClientGamesPlayedWithDataBlob) {
            let playing: CMsgClientGamesPlayed = frame.decode();
            let is_playing = !playing.games_played.is_empty();
            self.note(if is_playing { "play" } else { "stop" });
        } else if frame.is(EMsg::k_EMsgServiceMethodCallFromClient)
            && frame.header.target_job_name() == WEB_TOKEN_METHOD
        {
            self.note("web token");
            let mut header = session_header();
            header.jobid_target = frame.header.jobid_source;
            header.eresult = Some(1);
            let body = CAuthentication_AccessToken_GenerateForApp_Response {
                access_token: Some(RECORDED.access_token.clone()),
                ..Default::default()
            };
            let kind = EMsg::k_EMsgServiceMethodResponse;
            cm.send(&Frame::new(kind, header, &body));
        } else if frame.is(EMsg::k_EMsgClientToGC) {
            let message: CMsgGCClient = frame.decode();
            self.answer_gc(&Frame::parse(message.payload()));
        }
    }

    fn answer_gc(&self, request: &Frame) {
        let is = |kind: EGCItemMsg| request.kind == kind.value().cast_unsigned();
        if request.kind
            == EGCBaseClientMsg::k_EMsgGCClientHello
                .value()
                .cast_unsigned()
        {
            self.welcome();
        } else if is(EGCItemMsg::k_EMsgGCCasketItemLoadContents) {
            self.load(request.decode::<CMsgCasketItem>().casket_item_id());
        } else if is(EGCItemMsg::k_EMsgGCCasketItemAdd) {
            let message: CMsgCasketItem = request.decode();
            let (unit, item) = (message.casket_item_id(), message.item_item_id());
            self.note(format!("add {item} to {unit}"));
            self.move_item(item, Some(unit), unit, ADDED);
        } else if is(EGCItemMsg::k_EMsgGCCasketItemExtract) {
            let message: CMsgCasketItem = request.decode();
            let (unit, item) = (message.casket_item_id(), message.item_item_id());
            self.note(format!("remove {item} from {unit}"));
            self.move_item(item, None, unit, REMOVED);
        } else {
            self.answer_raw(request.kind, &request.body);
        }
    }

    /// The messages the crate encodes by hand. Ids and names in tests are short enough for the
    /// lengths to take one byte.
    fn answer_raw(&self, kind: u32, body: &[u8]) {
        match (kind, body) {
            (1006, [0x10, rest @ ..]) => {
                let (id, rest) = varint(rest);
                let name = String::from_utf8(rest[2..].to_vec()).unwrap();
                self.note(format!("name {id} {name}"));
                if self.state().rules.renames {
                    self.change(id, |item| item.name = Some(name));
                }
            }
            (2534, [0x10, rest @ ..]) => {
                let (id, _) = varint(rest);
                self.note(format!("activate {id}"));
                if self.state().rules.activates {
                    self.change(id, |item| item.expires = Some(1_800_000_000));
                    self.notice(id, UNLOCKED);
                }
            }
            (2534, [0x08, rest @ ..]) => {
                let (id, rest) = varint(rest);
                let (_, rest) = varint(&rest[1..]);
                let (points, _) = varint(&rest[1..]);
                self.note(format!("next offer {id} at {points}"));
                if self.state().rules.offers {
                    self.make_offer(id, if points == 0 { 3 } else { points as u32 - 1 });
                }
            }
            (2536, [0x10, rest @ ..]) => {
                let (id, rest) = varint(rest);
                let points = rest.get(1..).map_or(0, |rest| varint(rest).0);
                self.note(format!("show offer {id} at {points}"));
                if self.state().rules.offers {
                    self.show_inside(id);
                    self.notice(id, LOADED);
                }
            }
            _ => panic!("the GC was sent {kind}: {body:x?}"),
        }
    }

    fn encoded(&self, item: &Item) -> Vec<u8> {
        let state = self.state();
        let inside = state
            .items
            .iter()
            .filter(|other| other.inside == Some(item.id));
        encode(item, u32::try_from(inside.count()).unwrap())
    }

    fn welcome(&self) {
        self.note("hello");
        if !self.state().rules.welcomes {
            return;
        }
        let items = {
            let mut state = self.state();
            let loose = state.items.iter().filter(|item| item.inside.is_none());
            let loose: Vec<_> = loose.cloned().collect();
            state.known = loose.iter().map(|item| item.id).collect();
            loose
        };
        let objects = SubscribedType {
            type_id: Some(1),
            object_data: items.iter().map(|item| self.encoded(item)).collect(),
            ..Default::default()
        };
        let welcome = CMsgClientWelcome {
            outofdate_subscribed_caches: vec![CMsgSOCacheSubscribed {
                objects: vec![objects],
                ..Default::default()
            }],
            ..Default::default()
        };
        let kind = EGCBaseClientMsg::k_EMsgGCClientWelcome.value();
        self.gc_message(kind.cast_unsigned(), &welcome);
    }

    fn object(&self, kind: ESOMsg, item: &Item) {
        let object = CMsgSOSingleObject {
            type_id: Some(1),
            object_data: Some(self.encoded(item)),
            ..Default::default()
        };
        self.gc_message(kind.value().cast_unsigned(), &object);
    }

    pub fn notice(&self, unit: u64, kind: u32) {
        let notice = CMsgGCItemCustomizationNotification {
            item_id: vec![unit],
            request: Some(kind),
            ..Default::default()
        };
        let message = EGCItemMsg::k_EMsgGCItemCustomizationNotification.value();
        self.gc_message(message.cast_unsigned(), &notice);
    }

    fn items_where(&self, wanted: impl Fn(&Item) -> bool) -> Vec<Item> {
        let state = self.state();
        let items = state.items.iter().filter(|item| wanted(item));
        items.cloned().collect()
    }

    fn show_inside(&self, id: u64) {
        for item in self.items_where(|item| item.inside == Some(id)) {
            self.state().known.insert(item.id);
            self.object(ESOMsg::k_ESOMsg_Create, &item);
        }
    }

    fn load(&self, unit: u64) {
        self.note(format!("load {unit}"));
        if !self.state().rules.loads {
            return;
        }
        // The GC drops one unit's items when another loads.
        let stored = self.items_where(|item| item.inside.is_some());
        for item in stored {
            if self.state().known.remove(&item.id) {
                self.object(ESOMsg::k_ESOMsg_Destroy, &item);
            }
        }
        self.show_inside(unit);
        self.notice(unit, LOADED);
    }

    fn change(&self, id: u64, change: impl FnOnce(&mut Item)) {
        let item = {
            let mut state = self.state();
            let mut items = state.items.iter_mut();
            let item = items.find(|item| item.id == id).expect("no such item");
            change(item);
            item.clone()
        };
        if !self.state().known.insert(id) {
            self.object(ESOMsg::k_ESOMsg_Update, &item);
        } else {
            self.object(ESOMsg::k_ESOMsg_Create, &item);
        }
    }

    fn move_item(&self, item: u64, to: Option<u64>, unit: u64, done: u32) {
        let next = self.state().rules.moves.pop_front();
        let answer = next.unwrap_or(Move::Confirmed);
        if let Move::Refused(reason) = answer {
            return self.notice(unit, reason);
        }
        self.change(item, |item| item.inside = to);
        if self.state().rules.counts {
            self.change(unit, |_| {});
        }
        if let Move::Confirmed = answer {
            self.notice(unit, done);
        }
    }

    pub fn make_offer(&self, terminal: u64, points: u32) {
        self.put_offer(terminal, points);
        self.notice(terminal, LOADED);
    }

    /// The items of an offer without the notice that ends it.
    pub fn put_offer(&self, terminal: u64, points: u32) {
        let offered = {
            let mut state = self.state();
            state.next_offer_id += 1;
            let offered = Item {
                inside: Some(terminal),
                ..crate::items::loose(state.next_offer_id)
            };
            state.items.push(offered.clone());
            state.known.insert(offered.id);
            offered
        };
        self.change(terminal, |item| item.points = Some(points));
        self.object(ESOMsg::k_ESOMsg_Create, &offered);
    }
}

fn varint(bytes: &[u8]) -> (u64, &[u8]) {
    let length = bytes.iter().position(|byte| byte & 0x80 == 0).unwrap() + 1;
    let (value, rest) = bytes.split_at(length);
    let digits = value.iter().rev();
    let value = digits.fold(0, |value, byte| value << 7 | u64::from(byte & 0x7f));
    (value, rest)
}

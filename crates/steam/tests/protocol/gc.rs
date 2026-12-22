use std::time::Duration;

use oi_steam::gc::GcConnectionStatus;
use oi_steam::{GcEvent, SteamEvent};
use steam_vent_proto_common::protobuf::{Enum, EnumOrUnknown, Message};
use steam_vent_proto_csgo::cstrike15_gcmessages::{
    CMsgGCCStrike15_v2_ClientLogonFatalError, ECsgoGCMsg,
};
use steam_vent_proto_csgo::econ_gcmessages::{CMsgGCItemCustomizationNotification, EGCItemMsg};
use steam_vent_proto_csgo::gcsdk_gcmessages::cmsg_socache_subscribed::SubscribedType;
use steam_vent_proto_csgo::gcsdk_gcmessages::{CMsgClientWelcome, CMsgSOCacheSubscribed};
use steam_vent_proto_csgo::gcsdk_gcmessages::{CMsgConnectionStatus, GCConnectionStatus};
use steam_vent_proto_csgo::gcsystemmsgs::EGCBaseClientMsg;
use steam_vent_proto_steam::steammessages_clientserver_2::CMsgGCClient;
use tokio::time::Instant;

use crate::fake_steam::{Cm, Events, Session, logged_on};
use crate::goldens;

pub const CS2: u32 = 730;

pub fn send(cm: &Cm, kind: impl Enum, body: &impl Message) {
    cm.send_gc(
        CS2,
        kind.value().cast_unsigned(),
        body.write_to_bytes().unwrap(),
    );
}

/// The next GC event that is not the raw message.
pub async fn next_event(events: &mut Events) -> GcEvent {
    loop {
        match events.next().await {
            SteamEvent::Gc(GcEvent::Message { .. }) => {}
            SteamEvent::Gc(event) => return event,
            other => panic!("not from the GC: {other:?}"),
        }
    }
}

pub fn welcome(items: impl IntoIterator<Item = Vec<u8>>) -> CMsgClientWelcome {
    let objects = |type_id: i32, object_data| SubscribedType {
        type_id: Some(type_id),
        object_data,
        ..Default::default()
    };
    let cache = CMsgSOCacheSubscribed {
        // Something that is no item comes first, as it does from the real GC.
        objects: vec![
            objects(7, vec![vec![1, 2, 3]]),
            objects(1, items.into_iter().collect()),
        ],
        ..Default::default()
    };
    CMsgClientWelcome {
        outofdate_subscribed_caches: vec![cache],
        ..Default::default()
    }
}

/// A client with an open GC session and these items.
pub async fn playing(items: impl IntoIterator<Item = Vec<u8>>) -> Session {
    let mut session = logged_on().await;
    session.client.play_cs2().unwrap();
    session.cm.next_gc().await;
    send(
        &session.cm,
        EGCBaseClientMsg::k_EMsgGCClientWelcome,
        &welcome(items),
    );
    assert!(matches!(
        next_event(&mut session.events).await,
        GcEvent::Connected
    ));
    session
}

fn status(status: GCConnectionStatus) -> CMsgConnectionStatus {
    CMsgConnectionStatus {
        status: Some(EnumOrUnknown::new(status)),
        ..Default::default()
    }
}

#[tokio::test(start_paused = true)]
async fn starts_and_stops_playing_like_steam_user() {
    let mut session = logged_on().await;
    session.client.play_cs2().unwrap();
    session
        .cm
        .next_message()
        .await
        .assert_same(&goldens::frame("games played"));
    session.client.stop_playing().unwrap();
    session
        .cm
        .next_message()
        .await
        .assert_same(&goldens::frame("games stopped"));
}

#[tokio::test(start_paused = true)]
async fn says_hello_with_backoff_until_welcomed() {
    let mut session = logged_on().await;
    session.client.play_cs2().unwrap();
    session.cm.next_message().await;
    let start = Instant::now();
    let mut due = Duration::from_millis(500);
    for wait in [2, 4, 8, 16, 32, 60, 60] {
        let hello = session.cm.next_message().await;
        hello.assert_same(&goldens::frame("gc hello"));
        let late = start.elapsed().checked_sub(due).expect("too early");
        assert!(late < Duration::from_millis(20), "{late:?}");
        due += Duration::from_secs(wait);
    }
    assert!(!session.client.has_gc_session());
    let items = [goldens::item("painted weapon").bytes()];
    send(
        &session.cm,
        EGCBaseClientMsg::k_EMsgGCClientWelcome,
        &welcome(items),
    );
    assert!(matches!(
        next_event(&mut session.events).await,
        GcEvent::Connected
    ));
    assert!(session.client.has_gc_session());
    // Nothing but heartbeats from here on.
    let quiet = tokio::time::timeout(Duration::from_secs(200), session.cm.next_message());
    assert!(quiet.await.is_err());
}

#[tokio::test(start_paused = true)]
async fn says_hello_again_when_the_gc_goes_away() {
    let mut session = playing([goldens::item("painted weapon").bytes()]).await;
    let kind = EGCBaseClientMsg::k_EMsgGCClientConnectionStatus;
    send(
        &session.cm,
        kind,
        &status(GCConnectionStatus::GCConnectionStatus_HAVE_SESSION),
    );
    send(
        &session.cm,
        kind,
        &status(GCConnectionStatus::GCConnectionStatus_GC_GOING_DOWN),
    );
    let GcEvent::Disconnected(lost) = next_event(&mut session.events).await else {
        panic!()
    };
    assert_eq!(lost, GcConnectionStatus::GoingDown);
    assert!(!session.client.has_gc_session());
    assert_eq!(
        session.client.inventory().len(),
        1,
        "the last known inventory stays"
    );
    // Repeating it is no news.
    send(
        &session.cm,
        kind,
        &status(GCConnectionStatus::GCConnectionStatus_NO_SESSION),
    );
    assert_eq!(session.cm.next_gc().await.kind, goldens_kind("gc hello"));
    send(
        &session.cm,
        EGCBaseClientMsg::k_EMsgGCClientWelcome,
        &welcome([]),
    );
    assert!(matches!(
        next_event(&mut session.events).await,
        GcEvent::Connected
    ));
    assert!(session.client.inventory().is_empty());
}

fn goldens_kind(name: &str) -> u32 {
    let message: CMsgGCClient = goldens::frame(name).decode();
    message.msgtype() & 0x7FFF_FFFF
}

#[tokio::test(start_paused = true)]
async fn a_lost_steam_connection_ends_the_gc_session() {
    let mut session = playing([]).await;
    drop(session.cm);
    let GcEvent::Disconnected(lost) = next_event(&mut session.events).await else {
        panic!()
    };
    assert_eq!(lost, GcConnectionStatus::NoSession);
    assert!(matches!(
        session.events.next().await,
        SteamEvent::Disconnected { .. }
    ));
    let mut cm = session.accepting.next().await;
    cm.accept_logon().await;
    // Playing again is up to the caller.
    let quiet = tokio::time::timeout(Duration::from_secs(100), cm.next_message());
    assert!(quiet.await.is_err());
}

#[tokio::test(start_paused = true)]
async fn stopping_ends_the_session_quietly_and_ignores_a_late_welcome() {
    let mut session = playing([]).await;
    session.client.stop_playing().unwrap();
    session.cm.next_message().await;
    send(
        &session.cm,
        EGCBaseClientMsg::k_EMsgGCClientWelcome,
        &welcome([]),
    );
    let SteamEvent::Gc(GcEvent::Message { .. }) = session.events.next().await else {
        panic!()
    };
    assert!(session.events.is_quiet().await);
    assert!(!session.client.has_gc_session());
}

#[tokio::test(start_paused = true)]
async fn carries_raw_messages_both_ways() {
    let mut session = playing([]).await;
    session
        .client
        .send_gc(1006, b"\x0a\x08raw body".to_vec())
        .unwrap();
    session
        .cm
        .next_message()
        .await
        .assert_same(&goldens::frame("raw gc message"));

    session.cm.send_gc(570, 9000, b"another game".to_vec());
    session.cm.send_gc(CS2, 9001, b"answer".to_vec());
    let raw = CMsgGCClient {
        appid: Some(CS2),
        msgtype: Some(9002),
        payload: Some([&[0; 18][..], b"struct"].concat()),
        ..Default::default()
    };
    use steam_vent_proto_steam::enums_clientserver::EMsg::k_EMsgClientFromGC;
    session.cm.send_message(k_EMsgClientFromGC, &raw);
    for (expected_kind, expected_body) in [(9001, &b"answer"[..]), (9002, b"struct")] {
        let SteamEvent::Gc(GcEvent::Message { kind, body }) = session.events.next().await else {
            panic!()
        };
        assert_eq!((kind, &*body), (expected_kind, expected_body));
    }
}

#[tokio::test(start_paused = true)]
async fn reports_customizations_and_fatal_errors() {
    let mut session = playing([]).await;
    let kind = EGCItemMsg::k_EMsgGCItemCustomizationNotification;
    let notice = |item_id, request| CMsgGCItemCustomizationNotification {
        item_id,
        request: Some(request),
        ..Default::default()
    };
    send(&session.cm, kind, &notice(vec![], 1006));
    send(&session.cm, kind, &notice(vec![5, 6], 1007));
    let GcEvent::Customization { item_ids, kind } = next_event(&mut session.events).await else {
        panic!()
    };
    assert_eq!(
        (item_ids.iter().map(|id| id.0).collect(), kind),
        (vec![5, 6], 1007)
    );

    let error = CMsgGCCStrike15_v2_ClientLogonFatalError {
        errorcode: Some(4),
        message: Some("no".into()),
        ..Default::default()
    };
    let kind = ECsgoGCMsg::k_EMsgGCCStrike15_v2_ClientLogonFatalError;
    send(&session.cm, kind, &error);
    let GcEvent::FatalError { code, message } = next_event(&mut session.events).await else {
        panic!()
    };
    assert_eq!((code, message.as_str()), (4, "no"));
}

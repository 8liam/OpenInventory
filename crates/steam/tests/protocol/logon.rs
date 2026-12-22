use std::time::Duration;

use oi_steam::{EResult, EndReason, SteamEvent};
use steam_vent_proto_common::protobuf::Message;
use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_clientserver_2::CMsgClientPlayingSessionState;
use steam_vent_proto_steam::steammessages_clientserver_login::{
    CMsgClientAccountInfo, CMsgClientLoggedOff, CMsgClientLogon,
};
use tokio::time::Instant;

use crate::fake_steam::{
    FakeSteam, Frame, logged_on, logon_response, multi, session_header, start,
};
use crate::goldens;

/// The recording says it was made on Linux; ours depends on where the test runs.
fn with_recorded_os(mut logon: Frame, recorded: &Frame) -> Frame {
    let mut body: CMsgClientLogon = logon.decode();
    body.client_os_type = recorded.decode::<CMsgClientLogon>().client_os_type;
    logon.body = body.write_to_bytes().unwrap();
    logon
}

fn persona(name: &str) -> CMsgClientAccountInfo {
    CMsgClientAccountInfo {
        persona_name: Some(name.to_owned()),
        ..Default::default()
    }
}

#[tokio::test(start_paused = true)]
async fn logs_on_with_the_same_message_as_steam_user_both_times() {
    let (steam, mut accepting) = FakeSteam::new([]);
    let (client, mut events) = start(&steam, true);
    let mut cm = accepting.next().await;
    let first = goldens::frame("logon");
    assert!(!client.is_logged_on());
    with_recorded_os(cm.accept_logon().await, &first).assert_same(&first);
    assert!(matches!(events.next().await, SteamEvent::LoggedOn));
    assert!(client.is_logged_on());
    assert_eq!(client.steam_id().to_string(), goldens::RECORDED.steam_id);

    let moved = CMsgClientLoggedOff {
        eresult: Some(48),
        ..Default::default()
    };
    cm.send_message(EMsg::k_EMsgClientLoggedOff, &moved);
    let SteamEvent::Disconnected { eresult } = events.next().await else {
        panic!()
    };
    assert_eq!(eresult, EResult::TRY_ANOTHER_CM);
    assert!(!client.is_logged_on());

    let mut cm = accepting.next().await;
    let second = goldens::frame("second logon");
    with_recorded_os(cm.accept_logon().await, &second).assert_same(&second);
    assert!(matches!(events.next().await, SteamEvent::LoggedOn));
    assert_eq!(*steam.cell_ids.lock().unwrap(), [0, 52]);
}

#[tokio::test(start_paused = true)]
async fn reads_a_zipped_multi_in_order() {
    for zipped in [true, false] {
        let (steam, mut accepting) = FakeSteam::new([]);
        let (_client, mut events) = start(&steam, true);
        let mut cm = accepting.next().await;
        cm.next().await;
        let info = |name| {
            Frame::new(
                EMsg::k_EMsgClientAccountInfo,
                session_header(),
                &persona(name),
            )
        };
        let inner = multi(&[info("First"), info("Second")], !zipped);
        cm.send(&multi(&[logon_response(1), inner, info("Third")], zipped));
        assert!(matches!(events.next().await, SteamEvent::LoggedOn));
        for expected in ["First", "Second", "Third"] {
            let SteamEvent::PersonaName(name) = events.next().await else {
                panic!()
            };
            assert_eq!(name, expected);
        }
    }
}

#[tokio::test(start_paused = true)]
async fn reports_the_persona_name_only_when_it_changes() {
    let mut session = logged_on().await;
    for name in ["Liam", "Liam", "Other"] {
        session
            .cm
            .send_message(EMsg::k_EMsgClientAccountInfo, &persona(name));
    }
    for expected in ["Liam", "Other"] {
        let SteamEvent::PersonaName(name) = session.events.next().await else {
            panic!()
        };
        assert_eq!(name, expected);
    }
}

#[tokio::test(start_paused = true)]
async fn reports_when_another_device_is_playing() {
    let mut session = logged_on().await;
    for playing in [true, false] {
        let state = CMsgClientPlayingSessionState {
            playing_blocked: Some(playing),
            playing_app: Some(570),
            ..Default::default()
        };
        session
            .cm
            .send_message(EMsg::k_EMsgClientPlayingSessionState, &state);
        let SteamEvent::PlayingState { blocked, app_id } = session.events.next().await else {
            panic!()
        };
        assert_eq!((blocked, app_id), (playing, 570));
        assert_eq!(session.client.is_playing_blocked(), playing);
    }
}

#[tokio::test(start_paused = true)]
async fn sends_heartbeats_at_the_pace_steam_asked_for() {
    let mut session = logged_on().await;
    let start = Instant::now();
    for beat in 1..=3 {
        session
            .cm
            .next()
            .await
            .assert_same(&goldens::frame("heartbeat"));
        let late = start
            .elapsed()
            .saturating_sub(Duration::from_secs(9 * beat));
        assert!(start.elapsed() >= Duration::from_secs(9 * beat) - Duration::from_millis(1));
        assert!(late < Duration::from_millis(5), "{late:?}");
    }
}

#[tokio::test(start_paused = true)]
async fn logs_off_cleanly() {
    let mut session = logged_on().await;
    let client = session.client.clone();
    let logging_off = tokio::spawn(async move { client.log_off().await });
    session
        .cm
        .next()
        .await
        .assert_same(&goldens::frame("logoff"));
    assert!(!logging_off.is_finished());
    let bye = CMsgClientLoggedOff {
        eresult: Some(1),
        ..Default::default()
    };
    session.cm.send_message(EMsg::k_EMsgClientLoggedOff, &bye);
    logging_off.await.unwrap();
    assert!(matches!(
        session.events.next().await,
        SteamEvent::Ended(EndReason::LoggedOff)
    ));
    assert!(session.events.try_next().await.is_none());
    assert!(
        session.cm.try_next().await.is_none(),
        "the socket should be closed"
    );
    assert!(session.client.play_cs2().is_err());
    // Asking a client that has ended returns at once.
    session.client.log_off().await;
}

#[tokio::test(start_paused = true)]
async fn does_not_wait_long_for_a_logoff_nobody_confirms() {
    let session = logged_on().await;
    let start = Instant::now();
    session.client.log_off().await;
    assert_eq!(start.elapsed().as_secs(), 4);
}

#[tokio::test(start_paused = true)]
async fn dropping_the_last_handle_logs_off() {
    let mut session = logged_on().await;
    let clone = session.client.clone();
    drop(session.client);
    assert!(session.events.is_quiet().await && clone.is_logged_on());
    drop(clone);
    session
        .cm
        .next()
        .await
        .assert_same(&goldens::frame("logoff"));
}

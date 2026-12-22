use std::time::Duration;

use oi_steam::net::{ConnectError, FrameError};
use oi_steam::{EResult, EndReason, SteamEvent};
use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_base::{CMsgMulti, CMsgProtoBufHeader};
use steam_vent_proto_steam::steammessages_clientserver_login::CMsgClientLoggedOff;
use tokio::time::Instant;

use crate::fake_steam::{Events, FakeSteam, logged_on, logon_response, start};

fn logged_off(eresult: i32) -> CMsgClientLoggedOff {
    CMsgClientLoggedOff {
        eresult: Some(eresult),
        ..Default::default()
    }
}

async fn ended(events: &mut Events) -> EndReason {
    let SteamEvent::Ended(reason) = events.next().await else {
        panic!("not the end")
    };
    assert!(events.try_next().await.is_none());
    reason
}

#[tokio::test(start_paused = true)]
async fn a_refused_logon_ends_the_client_with_its_code() {
    // InvalidPassword, Expired, RateLimitExceeded, and a relogin code that is no logon retry.
    for code in [5, 27, 84, 3] {
        let (steam, mut accepting) = FakeSteam::new([]);
        let (client, mut events) = start(&steam, true);
        let mut cm = accepting.next().await;
        cm.next().await;
        cm.send(&logon_response(code));
        let reason = ended(&mut events).await;
        assert_eq!(reason.eresult(), Some(EResult(code)));
        assert!(!client.is_logged_on());
        assert!(accepting.is_idle());
    }
}

#[tokio::test(start_paused = true)]
async fn waits_longer_each_time_steam_puts_the_logon_off() {
    let (steam, mut accepting) = FakeSteam::new([]);
    // Without automatic relogin: this is still the first logon.
    let (_client, mut events) = start(&steam, false);
    let mut before = Instant::now();
    for (code, wait) in [
        (20, 0),
        (48, 1),
        (2, 2),
        (20, 4),
        (20, 8),
        (20, 16),
        (20, 32),
        (20, 60),
    ] {
        let mut cm = accepting.next().await;
        assert_eq!(before.elapsed().as_secs(), wait);
        before = Instant::now();
        cm.next().await;
        cm.send(&logon_response(code));
    }
    let mut cm = accepting.next().await;
    assert_eq!(before.elapsed().as_secs(), 60);
    cm.accept_logon().await;
    assert!(matches!(events.next().await, SteamEvent::LoggedOn));
}

#[tokio::test(start_paused = true)]
async fn tries_again_when_steam_never_answers_a_logon() {
    let (steam, mut accepting) = FakeSteam::new([]);
    let (_client, _events) = start(&steam, true);
    let _silent = accepting.next().await;
    let start = Instant::now();
    accepting.next().await.accept_logon().await;
    assert_eq!(start.elapsed().as_secs(), 5 + 1);
}

#[tokio::test(start_paused = true)]
async fn avoids_a_cm_that_hangs_up_before_the_logon() {
    let (steam, mut accepting) = FakeSteam::new([]);
    let (_client, mut events) = start(&steam, true);
    drop(accepting.next().await);
    accepting.next().await.accept_logon().await;
    assert!(matches!(events.next().await, SteamEvent::LoggedOn));
    assert_eq!(*steam.avoided.lock().unwrap(), ["cm1"]);
}

#[tokio::test(start_paused = true)]
async fn gets_past_connection_trouble() {
    let trouble = [
        ConnectError::TimedOut,
        ConnectError::Socket("refused".into()),
        ConnectError::Directory("down".into()),
    ];
    let (steam, mut accepting) = FakeSteam::new(trouble);
    let (_client, mut events) = start(&steam, true);
    let start = Instant::now();
    accepting.next().await.accept_logon().await;
    assert_eq!(start.elapsed().as_secs(), 2);
    assert!(matches!(events.next().await, SteamEvent::LoggedOn));
}

#[tokio::test(start_paused = true)]
async fn gives_up_when_there_are_no_servers() {
    let down = || ConnectError::Directory("down".into());
    let (steam, _accepting) = FakeSteam::new(std::iter::repeat_with(down).take(20));
    let (_client, mut events) = start(&steam, true);
    assert!(matches!(
        ended(&mut events).await,
        EndReason::Connect(ConnectError::Directory(_))
    ));
    assert_eq!(steam.cell_ids.lock().unwrap().len(), 10);

    let (steam, _accepting) = FakeSteam::new([ConnectError::NoServers]);
    let (_client, mut events) = start(&steam, true);
    assert!(matches!(
        ended(&mut events).await,
        EndReason::Connect(ConnectError::NoServers)
    ));
}

#[tokio::test(start_paused = true)]
async fn logs_on_again_after_losing_the_connection() {
    let mut session = logged_on().await;
    session.client.play_cs2().unwrap();
    drop(session.cm);
    let SteamEvent::Disconnected { eresult } = session.events.next().await else {
        panic!()
    };
    assert_eq!(eresult, EResult::NO_CONNECTION);
    let start = Instant::now();
    session.accepting.next().await.accept_logon().await;
    assert_eq!(start.elapsed(), Duration::from_secs(1));
    assert!(matches!(session.events.next().await, SteamEvent::LoggedOn));
}

#[tokio::test(start_paused = true)]
async fn does_not_fight_another_client_for_the_session() {
    // LoggedInElsewhere, LogonSessionReplaced, and an ordinary logoff.
    for code in [6, 34, 1] {
        let mut session = logged_on().await;
        session
            .cm
            .send_message(EMsg::k_EMsgClientLoggedOff, &logged_off(code));
        assert_eq!(
            ended(&mut session.events).await.eresult(),
            Some(EResult(code))
        );
        assert!(session.accepting.is_idle());
    }
}

#[tokio::test(start_paused = true)]
async fn without_automatic_relogin_a_lost_connection_is_the_end() {
    let (steam, mut accepting) = FakeSteam::new([]);
    let (_client, mut events) = start(&steam, false);
    let mut cm = accepting.next().await;
    cm.accept_logon().await;
    events.next().await;
    drop(cm);
    assert_eq!(
        ended(&mut events).await.eresult(),
        Some(EResult::NO_CONNECTION)
    );
}

#[tokio::test(start_paused = true)]
async fn logging_off_stops_a_logon_in_progress_and_a_wait_for_the_next() {
    let (steam, mut accepting) = FakeSteam::new([]);
    let (client, mut events) = start(&steam, true);
    let _silent = accepting.next().await;
    let start_time = Instant::now();
    client.log_off().await;
    assert_eq!(start_time.elapsed(), Duration::ZERO);
    assert!(matches!(ended(&mut events).await, EndReason::LoggedOff));

    let (steam, _accepting) = FakeSteam::new([ConnectError::Socket("refused".into())]);
    let (client, mut events) = start(&steam, true);
    tokio::time::sleep(Duration::from_millis(500)).await;
    client.log_off().await;
    assert!(matches!(ended(&mut events).await, EndReason::LoggedOff));
    assert_eq!(steam.cell_ids.lock().unwrap().len(), 1);
}

#[tokio::test(start_paused = true)]
async fn broken_frames_end_the_client() {
    let mut session = logged_on().await;
    session.cm.send_raw(vec![1, 2, 3]);
    assert!(matches!(
        ended(&mut session.events).await,
        EndReason::Frame(FrameError::Truncated)
    ));

    let mut session = logged_on().await;
    let not_zipped = CMsgMulti {
        size_unzipped: Some(10),
        message_body: Some(b"not a gzip".to_vec()),
        ..Default::default()
    };
    session.cm.send(&crate::fake_steam::Frame::new(
        EMsg::k_EMsgMulti,
        CMsgProtoBufHeader::new(),
        &not_zipped,
    ));
    assert!(matches!(
        ended(&mut session.events).await,
        EndReason::Frame(FrameError::Gzip)
    ));
}

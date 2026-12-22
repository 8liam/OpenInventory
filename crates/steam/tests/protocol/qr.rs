use std::sync::Arc;
use std::time::Duration;

use oi_steam::net::ConnectError;
use oi_steam::{AuthError, EResult, QrEvent, QrLogin};
use steam_vent_proto_common::protobuf::Message;
use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_auth_steamclient::{
    CAuthentication_BeginAuthSessionViaQR_Response as BeginResponse,
    CAuthentication_PollAuthSessionStatus_Request as PollRequest,
    CAuthentication_PollAuthSessionStatus_Response as PollResponse,
};
use steam_vent_proto_steam::steammessages_base::CMsgProtoBufHeader;
use steam_vent_proto_steam::steammessages_clientserver_login::CMsgClientLogonResponse;
use tokio::task::JoinHandle;
use tokio::time::Instant;

use crate::fake_steam::{Accepting, Cm, FakeSteam, Frame};
use crate::goldens::{self, RECORDED};

const LOGIN_TIMEOUT: Duration = Duration::from_secs(120);

fn answer(cm: &Cm, request: &Frame, body: &impl Message) {
    let header = CMsgProtoBufHeader {
        jobid_target: request.header.jobid_source,
        eresult: Some(1),
        ..Default::default()
    };
    cm.send(&Frame::new(EMsg::k_EMsgServiceMethodResponse, header, body));
}

/// What the recording was given to poll with.
fn begun() -> BeginResponse {
    let poll: PollRequest = goldens::frame("qr poll").decode();
    BeginResponse {
        client_id: poll.client_id,
        request_id: poll.request_id,
        challenge_url: Some("https://s.team/q/1/1".into()),
        interval: Some(5.0),
        ..Default::default()
    }
}

fn begin(steam: &Arc<FakeSteam>) -> JoinHandle<Result<QrLogin, AuthError>> {
    let steam = Arc::clone(steam);
    tokio::spawn(async move { QrLogin::begin(steam, LOGIN_TIMEOUT).await })
}

async fn begin_and_answer(cm: &mut Cm, response: &BeginResponse) {
    assert!(cm.next().await.is(EMsg::k_EMsgClientHello));
    let request = cm.next().await;
    let golden = goldens::frame("qr begin");
    assert_eq!(
        request.header.target_job_name(),
        golden.header.target_job_name()
    );
    answer(cm, &request, response);
}

async fn started() -> (QrLogin, Cm, Accepting) {
    let (steam, mut accepting) = FakeSteam::new([]);
    let beginning = begin(&steam);
    let mut cm = accepting.next().await;
    begin_and_answer(&mut cm, &begun()).await;
    (beginning.await.unwrap().unwrap(), cm, accepting)
}

/// Collects every event while `cm` is driven by the test.
fn watch(mut login: QrLogin) -> JoinHandle<Vec<QrEvent>> {
    tokio::spawn(async move {
        let mut events = Vec::new();
        while let Some(event) = login.next_event().await {
            if let QrEvent::ChallengeRefreshed(url) = &event {
                assert_eq!(login.challenge_url(), url);
            }
            events.push(event);
        }
        events
    })
}

#[tokio::test(start_paused = true)]
async fn a_scan_and_an_approval_sign_in() {
    let (login, mut cm, _accepting) = started().await;
    assert_eq!(login.challenge_url(), "https://s.team/q/1/1");
    let events = watch(login);

    let poll = cm.next().await;
    poll.assert_same(&goldens::frame("qr poll"));
    let new_id = goldens::frame("qr poll with a new client id")
        .decode::<PollRequest>()
        .client_id;
    let refreshed = PollResponse {
        new_client_id: new_id,
        new_challenge_url: Some("https://s.team/q/1/2".into()),
        ..Default::default()
    };
    answer(&cm, &poll, &refreshed);
    let start = Instant::now();
    let poll = cm.next().await;
    assert_eq!(start.elapsed().as_secs(), 5);
    poll.assert_same(&goldens::frame("qr poll with a new client id"));

    let scanned = PollResponse {
        had_remote_interaction: Some(true),
        ..Default::default()
    };
    answer(&cm, &poll, &scanned);
    let poll = cm.next().await;
    answer(&cm, &poll, &scanned);
    let poll = cm.next().await;
    let approved = PollResponse {
        refresh_token: Some(RECORDED.refresh_token.clone()),
        account_name: Some("someone".into()),
        had_remote_interaction: Some(true),
        ..Default::default()
    };
    answer(&cm, &poll, &approved);

    let events = events.await.unwrap();
    let [
        QrEvent::ChallengeRefreshed(url),
        QrEvent::Scanned,
        QrEvent::Authenticated(signed_in),
    ] = events.as_slice()
    else {
        panic!("{events:?}")
    };
    assert_eq!(url, "https://s.team/q/1/2");
    assert_eq!(signed_in.account_name, "someone");
    assert_eq!(signed_in.refresh_token.expose(), RECORDED.refresh_token);
    assert_eq!(
        signed_in.refresh_token.steam_id().to_string(),
        RECORDED.steam_id
    );
    let debug = format!("{events:?}");
    assert!(!debug.contains(&RECORDED.refresh_token), "{debug}");
    assert!(
        cm.try_next().await.is_none(),
        "the connection should be closed"
    );
}

#[tokio::test(start_paused = true)]
async fn times_out_when_nobody_scans() {
    let (login, mut cm, _accepting) = started().await;
    let start = Instant::now();
    let events = watch(login);
    while let Some(poll) = cm.try_next().await {
        answer(&cm, &poll, &PollResponse::new());
    }
    assert!(matches!(
        events.await.unwrap().as_slice(),
        [QrEvent::TimedOut]
    ));
    assert_eq!(start.elapsed().as_secs(), LOGIN_TIMEOUT.as_secs());
}

#[tokio::test(start_paused = true)]
async fn dropping_the_login_cancels_it() {
    let (login, mut cm, accepting) = started().await;
    drop(login);
    assert!(cm.try_next().await.is_none());
    assert!(accepting.is_idle());
}

#[tokio::test(start_paused = true)]
async fn moves_to_another_cm_when_sent_away_or_cut_off() {
    let (steam, mut accepting) = FakeSteam::new([ConnectError::TimedOut]);
    let beginning = begin(&steam);
    let mut cm = accepting.next().await;
    cm.next().await;
    let busy = CMsgClientLogonResponse {
        eresult: Some(48),
        ..Default::default()
    };
    cm.send(&Frame::new(
        EMsg::k_EMsgClientLogOnResponse,
        CMsgProtoBufHeader::new(),
        &busy,
    ));
    drop(accepting.next().await);
    begin_and_answer(&mut accepting.next().await, &begun()).await;
    beginning.await.unwrap().unwrap();
    assert_eq!(*steam.avoided.lock().unwrap(), ["cm2", "cm3"]);
}

#[tokio::test(start_paused = true)]
async fn failures_carry_what_steam_said() {
    let (steam, mut accepting) = FakeSteam::new([]);
    let beginning = begin(&steam);
    let mut cm = accepting.next().await;
    cm.next().await;
    let request = cm.next().await;
    let header = CMsgProtoBufHeader {
        jobid_target: request.header.jobid_source,
        eresult: Some(84),
        error_message: Some("slow down".into()),
        ..Default::default()
    };
    cm.send(&Frame::new(
        EMsg::k_EMsgServiceMethodResponse,
        header,
        &BeginResponse::new(),
    ));
    let error = beginning.await.unwrap().err().unwrap();
    assert_eq!(error.to_string(), "slow down");
    assert!(matches!(
        error,
        AuthError::Refused {
            eresult: EResult(84),
            ..
        }
    ));

    let beginning = begin(&steam);
    begin_and_answer(&mut accepting.next().await, &BeginResponse::new()).await;
    assert!(matches!(
        beginning.await.unwrap().err(),
        Some(AuthError::NoChallenge)
    ));

    let (login, _silent, _accepting) = started().await;
    let events = watch(login).await.unwrap();
    assert!(matches!(
        events.as_slice(),
        [QrEvent::Failed(AuthError::TimedOut(_))]
    ));
}

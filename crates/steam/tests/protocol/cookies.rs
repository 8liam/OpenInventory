use std::time::Duration;

use oi_steam::{EResult, SteamClient, SteamError, WebCookies};
use steam_vent_proto_steam::enums_clientserver::EMsg;
use steam_vent_proto_steam::steammessages_auth_steamclient::CAuthentication_AccessToken_GenerateForApp_Response as Response;
use tokio::task::JoinHandle;

use crate::fake_steam::{Cm, Frame, logged_on, session_header};
use crate::goldens::{self, RECORDED};

fn ask(client: &SteamClient) -> JoinHandle<Result<WebCookies, SteamError>> {
    let client = client.clone();
    tokio::spawn(async move { client.web_cookies().await })
}

fn answer(cm: &Cm, request: &Frame, eresult: i32, token: &str) {
    let mut header = session_header();
    header.jobid_target = request.header.jobid_source;
    header.eresult = Some(eresult);
    let body = Response {
        access_token: Some(token.to_owned()),
        ..Default::default()
    };
    cm.send(&Frame::new(
        EMsg::k_EMsgServiceMethodResponse,
        header,
        &body,
    ));
}

#[tokio::test(start_paused = true)]
async fn makes_the_cookies_steam_user_makes() {
    let mut session = logged_on().await;
    let asking = [ask(&session.client), ask(&session.client)];
    let request = session.cm.next_message().await;
    request.assert_same(&goldens::frame("access token request"));
    // Someone else's answer is not ours.
    let mut other = Frame::parse(&request.encode());
    other.header.jobid_source = Some(request.header.jobid_source() + 1);
    answer(&session.cm, &other, 1, "wrong");
    answer(&session.cm, &request, 1, &RECORDED.access_token);
    for asked in asking {
        let cookies = asked.await.unwrap().unwrap();
        let ours: Vec<&str> = cookies.iter().collect();
        assert_eq!(ours[0], RECORDED.cookies[0]);
        for (ours, recorded) in ours.iter().zip(&RECORDED.cookies).skip(1) {
            let (name, value) = ours.split_once('=').unwrap();
            let (recorded_name, recorded_value) = recorded.split_once('=').unwrap();
            assert_eq!((name, value.len()), (recorded_name, recorded_value.len()));
            assert!(value.bytes().all(|byte| byte.is_ascii_hexdigit()));
        }
        assert_eq!(ours.len(), RECORDED.cookies.len());
        let debug = format!("{cookies:?}");
        assert!(!debug.contains(&RECORDED.access_token), "{debug}");
        assert!(!debug.contains("steamLoginSecure"), "{debug}");
    }
}

#[tokio::test(start_paused = true)]
async fn uses_an_access_token_again_while_it_is_fresh() {
    let mut session = logged_on().await;
    let first = ask(&session.client);
    let request = session.cm.next_message().await;
    answer(&session.cm, &request, 1, &RECORDED.access_token);
    first.await.unwrap().unwrap();
    tokio::time::sleep(Duration::from_secs(590)).await;
    session.client.web_cookies().await.unwrap();
    tokio::time::sleep(Duration::from_secs(20)).await;
    let _later = ask(&session.client);
    let request = session.cm.next_message().await;
    request.assert_same(&goldens::frame("access token request"));
}

#[tokio::test(start_paused = true)]
async fn failures_are_errors_and_the_next_request_starts_over() {
    let mut session = logged_on().await;
    let refused = ask(&session.client);
    let request = session.cm.next_message().await;
    answer(&session.cm, &request, 15, "");
    let error = refused.await.unwrap().unwrap_err();
    assert!(
        matches!(error, SteamError::Refused(EResult(15))),
        "{error:?}"
    );

    let bad = ask(&session.client);
    let request = session.cm.next_message().await;
    answer(&session.cm, &request, 1, &RECORDED.refresh_token);
    assert!(matches!(bad.await.unwrap(), Err(SteamError::Token(_))));

    // Nobody answers this one; the next asks again.
    assert!(matches!(
        session.client.web_cookies().await,
        Err(SteamError::TimedOut)
    ));
    session.cm.next_message().await;
    let lost = ask(&session.client);
    session.cm.next_message().await;
    drop(session.cm);
    assert!(matches!(lost.await.unwrap(), Err(SteamError::NotLoggedOn)));
}

#[tokio::test(start_paused = true)]
async fn nothing_can_be_asked_while_logged_off() {
    let mut session = logged_on().await;
    drop(session.cm);
    session.events.next().await;
    assert!(matches!(
        session.client.web_cookies().await,
        Err(SteamError::NotLoggedOn)
    ));
    assert!(matches!(
        session.client.play_cs2(),
        Err(SteamError::NotLoggedOn)
    ));
    assert!(matches!(
        session.client.send_gc(1, vec![]),
        Err(SteamError::NotLoggedOn)
    ));
}

use std::sync::Arc;
use std::time::Duration;

use oi_steam::{QrLogin, WebSocketConnector, qr_code};

/// Talks to the real Steam without an account: starts a sign-in nobody will approve, then drops
/// it. Run it by hand: `cargo test -p oi-steam -- --ignored --nocapture`.
#[tokio::test]
#[ignore = "needs the internet"]
async fn steam_gives_us_a_qr_challenge() {
    let connector = Arc::new(WebSocketConnector::new().unwrap());
    let mut login = QrLogin::begin(connector, Duration::from_secs(60))
        .await
        .unwrap();
    let url = login.challenge_url().to_owned();
    assert!(url.starts_with("https://s.team/q/"), "{url}");
    assert!(qr_code::svg(&url).unwrap().starts_with("<svg"));
    println!(
        "challenge URL of {} characters on https://s.team/q/",
        url.len()
    );
    // Steam accepts a poll, and has nothing to say while nobody scans.
    let waited = tokio::time::timeout(Duration::from_secs(8), login.next_event()).await;
    assert!(waited.is_err(), "{waited:?}");
}

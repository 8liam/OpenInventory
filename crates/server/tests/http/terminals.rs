//! Giving up the offer of a Terminal, with the id the Rust app sends. The recorded requests are
//! without it.

use serde_json::Value;

use crate::client::{Answer, Call, send};
use crate::test_server::{Setup, TestServer};

const CHANGED: &str = r#"{"error":"This Terminal has a different offer now, so nothing was given up. Look at that one first."}"#;
const INVALID: &str = r#"{"error":"Invalid offer request"}"#;

/// `offer` is JSON. The Terminal has more than two offers.
async fn ask(server: &TestServer, path: &str, offer: Option<&str>) -> Answer {
    let offer = offer.map_or_else(String::new, |offer| format!(r#","offerId":{offer}"#));
    let body = format!(r#"{{"accountId":"76561198000000001","id":"41000000021"{offer}}}"#);
    let path = format!("/api/terminals/{path}?currency=USD&marketplace=buff163");
    send(server.address, &Call::post(&path, &body)).await
}

/// The offer on the table, as a JSON string.
fn first_offer(answer: &Answer) -> String {
    assert_eq!(answer.status, 200, "{}", answer.text());
    let answer: Value = serde_json::from_str(answer.text()).unwrap();
    answer["offers"][0]["id"].to_string()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_gives_up_only_the_offer_it_names() {
    let server = TestServer::start(Setup::default()).await;
    let first = first_offer(&ask(&server, "offer", None).await);
    let refused = ask(&server, "next-offer", Some(r#""1""#)).await;
    assert_eq!((refused.status, refused.text()), (409, CHANGED));
    assert_eq!(first_offer(&ask(&server, "offer", None).await), first);

    let second = first_offer(&ask(&server, "next-offer", Some(&first)).await);
    assert_ne!(second, first);
    // The same request once more is about an offer that is gone.
    let refused = ask(&server, "next-offer", Some(&first)).await;
    assert_eq!((refused.status, refused.text()), (409, CHANGED));
    assert_eq!(first_offer(&ask(&server, "offer", None).await), second);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_offer_that_can_not_be_one_is_not_taken_for_none() {
    let server = TestServer::start(Setup::default()).await;
    let first = first_offer(&ask(&server, "offer", None).await);
    for offer in ["null", "71", r#""""#, r#""abc""#, r#""inventory""#] {
        let refused = ask(&server, "next-offer", Some(offer)).await;
        assert_eq!((refused.status, refused.text()), (400, INVALID), "{offer}");
    }
    assert_eq!(first_offer(&ask(&server, "offer", None).await), first);
}

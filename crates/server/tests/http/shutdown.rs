//! Stopping while pages are open.

use std::time::Duration;

use tokio::io::AsyncWriteExt;
use tokio::net::TcpStream;
use tokio::time::{Instant, timeout};

use crate::client::{Call, open, send};
use crate::test_server::{Setup, TestServer};

/// Well under the 5 s a response under way is given.
const PROMPT: Duration = Duration::from_secs(2);

#[tokio::test(flavor = "multi_thread")]
async fn stopping_ends_event_streams_at_once_and_refuses_new_connections() {
    let server = TestServer::start(Setup::default()).await;
    let address = server.address;
    let mut events = open(address, &Call::get("/api/events")).await;
    assert!(events.next_frame().await.unwrap().starts_with("data: {"));
    // A browser keeps its connections open between requests.
    let _idle = TcpStream::connect(address).await.unwrap();
    timeout(PROMPT, server.stop()).await.unwrap();
    assert_eq!(events.next_frame().await, None);
    assert!(TcpStream::connect(address).await.is_err());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_that_never_finishes_is_cut_after_the_grace_period() {
    let server = TestServer::start(Setup::default()).await;
    let mut stuck = TcpStream::connect(server.address).await.unwrap();
    let head = "POST /api/accounts/login HTTP/1.1\r\nhost: localhost\r\n\
        authorization: Basic Omh1bnRlcjI=\r\ncontent-type: application/json\r\ncontent-length: 10\r\n\r\n{";
    stuck.write_all(head.as_bytes()).await.unwrap();
    // Answered, so the server has read what came before it on the other connection.
    assert_eq!(
        send(server.address, &Call::get("/healthz")).await.status,
        200
    );
    let asked = Instant::now();
    server.stop().await;
    let took = asked.elapsed();
    assert!(took >= Duration::from_secs(5), "{took:?}");
    assert!(took < Duration::from_secs(8), "{took:?}");
}

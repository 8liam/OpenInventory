//! The desktop's own connection to the server, without a window.

use crate::harness::Fixture;
use futures::StreamExt;
use futures::executor::block_on;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::AppSnapshot;
use oi_ui::platform::{Request, RequestError, StreamEvent};

#[test]
fn the_live_connection_brings_the_accounts() {
    let fixture = Fixture::start("main");
    let host = fixture.native_host();
    let mut events = host.events(storage_api::EVENTS);
    let Some(StreamEvent::Message(message)) = block_on(events.next()) else {
        panic!("no message came");
    };
    let state: AppSnapshot = serde_json::from_str(&message).unwrap();
    assert_eq!(state.accounts.len(), 2);
}

#[test]
fn a_refusal_carries_the_servers_words() {
    let fixture = Fixture::start("main");
    let request = Request {
        path: storage_api::DASHBOARD.to_owned(),
        body: None,
    };
    let answer = block_on(fixture.native_host().request(request));
    let Err(RequestError::Refused { status, message }) = answer else {
        panic!("{answer:?}");
    };
    assert_eq!(status, 400);
    assert!(!message.starts_with("Request failed"), "{message}");
}

#[test]
fn a_choice_is_there_again_after_a_restart() {
    let fixture = Fixture::start("empty");
    fixture.native_host().write_stored("account", "all");
    let stored = fixture.native_host().read_stored("account");
    assert_eq!(stored.as_deref(), Some("all"));
}

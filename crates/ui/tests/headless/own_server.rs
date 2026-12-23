//! The window signs in to its own server.

use crate::harness::{Fixture, MAIN};
use futures::executor::block_on;
use oi_core::storage::config::storage_api as api;
use oi_ui::platform::Request;
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::time::Duration;

const PATIENCE: Duration = Duration::from_secs(30);
const WRONG: &str = "Basic Ondyb25n";

/// The status of the answer to a request made without this app's client.
fn status_of(
    server: SocketAddr,
    (method, path, body): (&str, &str, &str),
    headers: &[(&str, &str)],
) -> u16 {
    let mut stream = TcpStream::connect(server).unwrap();
    stream.set_read_timeout(Some(PATIENCE)).unwrap();
    let mut request = format!(
        "{method} {path} HTTP/1.1\r\nconnection: close\r\ncontent-type: application/json\r\ncontent-length: {}\r\n",
        body.len()
    );
    for (name, value) in headers {
        request.push_str(&format!("{name}: {value}\r\n"));
    }
    write!(stream, "{request}\r\n{body}").unwrap();
    // Only the first line, because an event stream has no end.
    let mut line = [0; "HTTP/1.1 401".len()];
    stream.read_exact(&mut line).unwrap();
    let line = String::from_utf8(line.into()).unwrap();
    line.strip_prefix("HTTP/1.1 ").unwrap().parse().unwrap()
}

#[test]
fn a_request_that_does_not_sign_in_gets_nothing_and_changes_nothing() {
    let fixture = Fixture::start("main");
    let host = fixture.native_host();
    let read = |path: &str| {
        let request = Request {
            path: path.to_owned(),
            body: None,
        };
        block_on(host.request(request)).unwrap()
    };
    let prices = "currency=USD&marketplace=buff163";
    let watchlist = format!("{}?{prices}", api::WATCHLIST);
    let before = (read(api::STATE), read(&watchlist));

    let account = format!(r#"{{"accountId":"{MAIN}"}}"#);
    let label = format!(r#"{{"accountId":"{MAIN}","label":"alt"}}"#);
    let watched = r#"{"marketHashName":"AK-47 | Redline (Field-Tested)","currency":"USD","marketplace":"buff163"}"#;
    let reads = [
        api::STATE,
        api::EVENTS,
        api::ITEMS,
        api::DASHBOARD,
        api::WATCHLIST,
        api::WATCHLIST_SEARCH,
        api::CASES,
        api::TRADE_UP,
        api::TRADE_UP_ODDS,
        api::TRADE_UP_FINDER,
        "/api/nothing",
        "/",
    ];
    let writes = [
        (api::ACCOUNT_LABEL, label.as_str()),
        (api::ACCOUNT_REMOVE, &account),
        (api::ACCOUNT_CONNECT, &account),
        (api::ACCOUNT_RECONNECT, &account),
        (api::ACCOUNT_LOGIN, "{}"),
        (api::ACCOUNT_LOGIN_CANCEL, "{}"),
        (api::WATCHLIST_ADD, watched),
        (api::WATCHLIST_REMOVE, "{}"),
        (api::REFRESH, "{}"),
        (api::TRANSFER, "{}"),
        (api::TRANSFER_PLAN, "{}"),
        (api::TRANSFER_CANCEL, &account),
        (api::TRANSFER_DISMISS, &account),
        (api::RENAME_UNIT, "{}"),
        (api::ITEM_NOTE, "{}"),
        (api::ACTIVATE_TERMINAL, "{}"),
        (api::TERMINAL_OFFER, "{}"),
        (api::TERMINAL_NEXT_OFFER, "{}"),
        (api::CASES_SYNC, &account),
    ];
    let calls = reads.map(|path| ("GET", path, "")).into_iter();
    let calls = calls.chain(writes.map(|(path, body)| ("POST", path, body)));
    let server = fixture.address();
    let address = server.to_string();
    for call in calls {
        let own = ("host", address.as_str());
        assert_eq!(status_of(server, call, &[own]), 401, "{call:?}");
        let wrong = [own, ("authorization", WRONG)];
        assert_eq!(status_of(server, call, &wrong), 401, "{call:?}");
        let elsewhere = [("host", "elsewhere.example")];
        assert_eq!(status_of(server, call, &elsewhere), 403, "{call:?}");
    }
    assert_eq!((read(api::STATE), read(&watchlist)), before);
}

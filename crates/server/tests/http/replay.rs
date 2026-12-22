//! Every request recorded from the TypeScript server, answered again by this one.

use std::collections::BTreeMap;
use std::net::SocketAddr;

use serde_json::Value;
use tokio::task::JoinSet;

use crate::client::{open, send};
use crate::golden::{Exchange, Stream, Suite, suites};
use crate::test_server::{Setup, TestServer, static_site};

/// Set by the HTTP stack of whichever server answers. The recorder left them out too.
const TRANSPORT_HEADERS: [&str; 4] = ["date", "connection", "keep-alive", "transfer-encoding"];
const SUITES: usize = 38;
const EXCHANGES: usize = 403;
const SHOWN: usize = 240;

const POLICY_HEADER: &str = "content-security-policy";
/// The one thing this server adds: its pages say what they may load. The recorded pages have no
/// inline script, so theirs has no hash.
const POLICY: &str = "default-src 'self'; style-src 'self' 'unsafe-inline'; \
    img-src 'self' data: https:; media-src 'self' https:; object-src 'none'; base-uri 'none'; \
    form-action 'self'; frame-ancestors 'none'; script-src 'self' 'wasm-unsafe-eval'";

/// Answers whose recorded key order comes from the harness, not from the app: the first is a state
/// typed into `scenarios.json`, the second is put together by the harness's own fake gateway. Both
/// have `plan` before `failures`. The app's real gateway writes it last, as this server does. The
/// values must still be the same.
const HARNESS_KEY_ORDER: [(&str, &str); 2] = [
    ("state-transfer-failed", "/api/state"),
    ("transfer", "State after cancelling the move"),
];

fn is_same_json(a: &str, b: &str) -> bool {
    let value = |text| serde_json::from_str::<Value>(text).unwrap();
    value(a) == value(b)
}

/// The headers a golden holds: not the transport's, and no length where it depends on the
/// compressor or may be left out.
fn recorded(headers: Vec<(String, String)>) -> BTreeMap<String, String> {
    let mut kept: BTreeMap<_, _> = headers.into_iter().collect();
    kept.retain(|name, _| !TRANSPORT_HEADERS.contains(&name.as_str()));
    let is_empty = kept.get("content-length").is_some_and(|size| size == "0");
    if is_empty || kept.contains_key("content-encoding") {
        kept.remove("content-length");
    }
    kept
}

fn expected_headers(exchange: &Exchange) -> BTreeMap<String, String> {
    let mut headers = exchange.response.headers.clone();
    let is_page = |kind: &String| kind.starts_with("text/html");
    if headers.get("content-type").is_some_and(is_page) {
        headers.insert(POLICY_HEADER.to_owned(), POLICY.to_owned());
    }
    headers
}

/// Where two texts part, with a little of what comes before.
fn difference(expected: &str, actual: &str) -> String {
    let same = expected
        .bytes()
        .zip(actual.bytes())
        .take_while(|(a, b)| a == b);
    let start = same.count().saturating_sub(SHOWN / 3);
    let excerpt = |text: &str| {
        let bytes = &text.as_bytes()[start.min(text.len())..];
        String::from_utf8_lossy(&bytes[..bytes.len().min(SHOWN)]).into_owned()
    };
    format!(
        "from byte {start}\n  expected {}\n  got      {}",
        excerpt(expected),
        excerpt(actual)
    )
}

struct Seen {
    status: u16,
    headers: Vec<(String, String)>,
    bodies: Vec<String>,
}

async fn follow(address: SocketAddr, exchange: &Exchange, script: &Stream) -> Seen {
    let mut events = open(address, &exchange.request.call()).await;
    let mut frames = vec![events.next_frame().await.unwrap()];
    for step in &script.then {
        let answer = send(address, &step.call()).await;
        assert!(answer.status < 300, "{}", answer.text());
        frames.push(events.next_frame().await.unwrap());
    }
    if script.keep_alive {
        frames.push(events.next_frame().await.unwrap());
    }
    Seen {
        status: events.status,
        headers: events.headers,
        bodies: frames,
    }
}

async fn replay(address: SocketAddr, suite: &str, exchange: &Exchange) -> Vec<String> {
    let (seen, expected) = if let Some(script) = &exchange.request.stream {
        let seen = follow(address, exchange, script).await;
        (seen, exchange.response.frames())
    } else {
        let answer = send(address, &exchange.request.call()).await;
        let seen = Seen {
            status: answer.status,
            bodies: vec![answer.text().to_owned()],
            headers: answer.headers,
        };
        (seen, vec![exchange.response.text()])
    };
    let mut differences = Vec::new();
    if seen.status != exchange.response.status {
        let recorded = exchange.response.status;
        differences.push(format!("status {}, not {recorded}", seen.status));
    }
    let (headers, wanted) = (recorded(seen.headers), expected_headers(exchange));
    if headers != wanted {
        differences.push(format!(
            "headers\n  expected {wanted:?}\n  got      {headers:?}"
        ));
    }
    assert_eq!(seen.bodies.len(), expected.len());
    let ignores_key_order = HARNESS_KEY_ORDER.contains(&(suite, exchange.name.as_str()));
    for (body, wanted) in seen.bodies.iter().zip(&expected) {
        let is_same = body == wanted || (ignores_key_order && is_same_json(body, wanted));
        if !is_same {
            differences.push(format!("body {}", difference(wanted, body)));
        }
    }
    differences
}

async fn run(suite: Suite) -> (usize, Vec<String>) {
    let server = TestServer::start(Setup {
        scenario: &suite.scenario,
        env: suite.env,
        sql: &suite.sql,
        web_dir: suite.serves_static_site.then(static_site),
    })
    .await;
    let mut failures = Vec::new();
    // In order: a suite's requests build on each other.
    for exchange in &suite.exchanges {
        let differences = replay(server.address, &suite.name, exchange).await;
        for difference in differences {
            failures.push(format!("{} / {}: {difference}", suite.name, exchange.name));
        }
    }
    server.stop().await;
    (suite.exchanges.len(), failures)
}

#[tokio::test(flavor = "multi_thread")]
async fn every_recorded_request_is_answered_as_the_typescript_server_did() {
    let suites = suites();
    assert_eq!(suites.len(), SUITES);
    let mut running: JoinSet<_> = suites.into_iter().map(run).collect();
    let (mut replayed, mut failures) = (0, Vec::new());
    while let Some(suite) = running.join_next().await {
        let (count, found) = suite.unwrap();
        replayed += count;
        failures.extend(found);
    }
    failures.sort();
    println!(
        "{replayed} exchanges replayed, {} differences",
        failures.len()
    );
    assert_eq!(replayed, EXCHANGES);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

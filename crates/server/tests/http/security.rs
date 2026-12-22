//! What a hostile page, network or client may try.

use std::collections::HashMap;
use std::fs;

use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use oi_server::config::env;

use crate::client::{Call, open, send};
use crate::test_server::{Setup, TestServer};

const LABEL: &str = "/api/accounts/label";
/// In the state once [`rename_to`] has gone through with `alt`, and not before.
const ALT: &str = r#""label":"alt""#;
const TOO_LARGE: &str = r#"{"error":"Request too large"}"#;
const NOT_ALLOWED_HOST: &str = "Host not allowed";

fn rename_to(label: &str) -> Call {
    let body = format!(r#"{{"accountId":"76561198000000002","label":"{label}"}}"#);
    Call::post(LABEL, &body)
}

async fn state(server: &TestServer) -> String {
    let answer = send(server.address, &Call::get("/api/state")).await;
    answer.text().to_owned()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_name_an_attacker_can_point_here_is_refused_everywhere() {
    let server = TestServer::start(Setup::default()).await;
    for host in [
        "evil.example",
        "evil.example:4174",
        "localhost.evil.example",
        "127.0.0.1.nip.io",
    ] {
        for path in ["/", "/api/state", "/api/events", "/assets/index-parity.js"] {
            let answer = send(server.address, &Call::get(path).header("host", host)).await;
            assert_eq!(answer.status, 403, "{host}{path}");
            assert!(
                answer.text().contains(NOT_ALLOWED_HOST),
                "{}",
                answer.text()
            );
        }
        let write = rename_to("alt").header("host", host);
        assert_eq!(send(server.address, &write).await.status, 403, "{host}");
    }
    assert!(!state(&server).await.contains(ALT));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_write_from_another_site_is_refused_and_changes_nothing() {
    let server = TestServer::start(Setup::default()).await;
    for origin in [
        "https://evil.example",
        "null",
        "http://localhost:1",
        "https://{host}.evil.example",
    ] {
        let write = rename_to("alt").header("origin", origin);
        let answer = send(server.address, &write).await;
        assert_eq!(answer.status, 403, "{origin}");
    }
    // What a form can send without asking first.
    let mut form = rename_to("alt");
    form.headers = vec![("content-type".to_owned(), "text/plain".to_owned())];
    assert_eq!(send(server.address, &form).await.status, 415);
    assert!(!state(&server).await.contains(ALT));

    let own = rename_to("alt").header("origin", "http://{host}");
    assert_eq!(send(server.address, &own).await.status, 204);
    assert!(state(&server).await.contains(ALT));
}

#[tokio::test(flavor = "multi_thread")]
async fn nothing_but_health_answers_without_the_password() {
    let password = (env::PASSWORD.to_owned(), "hunter2".to_owned());
    let server = TestServer::start(Setup {
        env: HashMap::from([password]),
        ..Setup::default()
    })
    .await;
    let basic = |pair: &str| format!("Basic {}", BASE64_STANDARD.encode(pair));
    let refused = [
        String::new(),
        "Basic".to_owned(),
        "Basic !!!".to_owned(),
        "Bearer hunter2".to_owned(),
        basic("hunter2"),
        basic("user:"),
        basic("user:hunter"),
        basic("user:hunter22"),
        basic("user:Hunter2"),
    ];
    for path in [
        "/",
        "/api/state",
        "/api/events",
        "/assets/index-parity.js",
        "/nope.js",
    ] {
        let answer = send(server.address, &Call::get(path)).await;
        assert_eq!((answer.status, answer.text()), (401, ""), "{path}");
        for value in &refused {
            let call = Call::get(path).header("authorization", value);
            assert_eq!(
                send(server.address, &call).await.status,
                401,
                "{path} {value}"
            );
        }
    }
    assert_eq!(send(server.address, &rename_to("alt")).await.status, 401);
    assert_eq!(
        send(server.address, &Call::get("/healthz")).await.status,
        200
    );
    let known = Call::get("/api/state").header("authorization", &basic("anyone:hunter2"));
    assert_eq!(send(server.address, &known).await.status, 200);
}

#[tokio::test(flavor = "multi_thread")]
async fn no_path_reaches_a_file_outside_the_web_folder() {
    const SECRET: &str = "outside the web folder";
    let folder = tempfile::tempdir().unwrap();
    let web = folder.path().join("web");
    fs::create_dir_all(web.join("assets")).unwrap();
    fs::create_dir_all(folder.path().join("web-private")).unwrap();
    fs::write(web.join("index.html"), "<!doctype html>shell").unwrap();
    fs::write(folder.path().join("secret.txt"), SECRET).unwrap();
    fs::write(folder.path().join("web-private/secret.txt"), SECRET).unwrap();
    let server = TestServer::start(Setup {
        web_dir: Some(web),
        ..Setup::default()
    })
    .await;
    let absolute = folder.path().join("secret.txt");
    let paths = [
        "/../secret.txt",
        "/assets/../../secret.txt",
        "/%2e%2e/secret.txt",
        "/%2E%2E%2Fsecret.txt",
        "/..%2fsecret.txt",
        "/assets/..%2f..%2fsecret.txt",
        "/%252e%252e%252fsecret.txt",
        "/..%5csecret.txt",
        "/..\\secret.txt",
        "/..%00/secret.txt",
        "/../web-private/secret.txt",
        "/..%2fweb-private%2fsecret.txt",
        &format!("/{}", absolute.display()),
        &format!("/%2f{}", absolute.display()),
        "/%",
        "/%ff%fe.txt",
    ];
    for path in paths {
        let answer = send(server.address, &Call::get(path)).await;
        assert!(!answer.text().contains(SECRET), "{path}");
        assert!(
            [200, 400, 403, 404].contains(&answer.status),
            "{path} {}",
            answer.status
        );
        if answer.status == 200 {
            assert_eq!(answer.text(), "<!doctype html>shell", "{path}");
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_body_over_the_limit_is_refused_with_or_without_a_length() {
    let server = TestServer::start(Setup::default()).await;
    let mut big = Call::post(LABEL, "{}");
    big.body.resize(8 * 1024 * 1024, b' ');
    let answer = send(server.address, &big).await;
    assert_eq!((answer.status, answer.text()), (400, TOO_LARGE));

    // Chunked, so only counting the bytes as they arrive can tell.
    let size = big.body.len();
    let mut chunked = format!("{size:x}\r\n").into_bytes();
    chunked.append(&mut big.body);
    chunked.extend_from_slice(b"\r\n0\r\n\r\n");
    big.body = chunked;
    big = big.header("transfer-encoding", "chunked");
    let answer = send(server.address, &big).await;
    assert_eq!((answer.status, answer.text()), (400, TOO_LARGE));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_page_that_stops_reading_gets_the_latest_state_and_not_every_one_before_it() {
    // More than the system's own buffers hold: a state is about 1.5 kB.
    const CHANGES: usize = 6_000;
    let server = TestServer::start(Setup::default()).await;
    let mut slow = open(server.address, &Call::get("/api/events")).await;
    for change in 0..CHANGES {
        let label = if change % 2 == 0 { "alt" } else { "trade" };
        let answer = send(server.address, &rename_to(label)).await;
        assert_eq!(answer.status, 204);
    }
    // The other pages are served as before.
    let mut other = open(server.address, &Call::get("/api/events")).await;
    let latest = other.next_frame().await.unwrap();

    let mut frames = 1;
    while slow.next_frame().await.unwrap() != latest {
        frames += 1;
    }
    assert!(frames < CHANGES, "{frames} frames were kept for it");
}

#[tokio::test(flavor = "multi_thread")]
async fn malformed_request_targets_are_refused() {
    let password = (env::PASSWORD.to_owned(), "hunter2".to_owned());
    for env in [HashMap::new(), HashMap::from([password])] {
        let server = TestServer::start(Setup {
            env,
            ..Setup::default()
        })
        .await;
        for target in [
            "//",
            "///",
            "//[",
            "//:0/",
            "//evil.example/api/state",
            "/\\",
            "/\\evil.example",
            "*",
            "?",
            "items",
            "http://",
            "http://[/",
            "/api/state HTTP/1.1 /",
        ] {
            for method in ["GET", "POST", "OPTIONS"] {
                let mut call = Call::get(target);
                call.method = Some(method.to_owned());
                let answer = send(server.address, &call).await;
                assert_eq!(answer.status, 400, "{method} {target}");
            }
        }
        let health = send(server.address, &Call::get("/healthz")).await;
        assert_eq!((health.status, health.text()), (200, "ok"));
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn pictures_are_fetched_only_from_the_hosts_items_name() {
    let server = TestServer::start(Setup::default()).await;
    let picture = |address: &str| Call::get(&format!("/api/image?url={address}"));
    for address in [
        "http%3A%2F%2F127.0.0.1%2Fadmin",
        "https%3A%2F%2F192.168.1.1%2Fa.png",
        "https%3A%2F%2Fcdn.steamstatic.com.evil.example%2Fa.png",
        "",
    ] {
        let answer = send(server.address, &picture(address)).await;
        assert_eq!(answer.status, 400, "{address}");
    }
    // Allowed, and then the fixture has no network.
    let allowed = picture("https%3A%2F%2Fcdn.steamstatic.com%2Fa.png");
    assert_eq!(send(server.address, &allowed).await.status, 502);
}

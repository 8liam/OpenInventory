//! Files the build packed with Brotli.

use std::fs;

use crate::client::{Call, send};
use crate::test_server::{Setup, TestServer};

const WASM: &str = "/assets/app-1a2b.wasm";
const PLAIN: &str = "the plain file";
/// Not Brotli: the server hands the copy out as it is.
const PACKED: &str = "the packed copy";

#[tokio::test(flavor = "multi_thread")]
async fn a_packed_copy_goes_only_to_a_browser_that_takes_it() {
    let web = tempfile::tempdir().unwrap();
    let assets = web.path().join("assets");
    fs::create_dir(&assets).unwrap();
    fs::write(web.path().join("index.html"), "<!doctype html>").unwrap();
    fs::write(web.path().join("logo.svg"), PLAIN).unwrap();
    // Without a hash in its name a copy could be older than the file.
    fs::write(web.path().join("logo.svg.br"), PACKED).unwrap();
    fs::write(assets.join("app-1a2b.wasm"), PLAIN).unwrap();
    fs::write(assets.join("app-1a2b.wasm.br"), PACKED).unwrap();
    fs::write(assets.join("app-1a2b.js"), PLAIN).unwrap();
    let server = TestServer::start(Setup {
        web_dir: Some(web.path().to_owned()),
        ..Setup::default()
    })
    .await;
    for (path, accepted, encoding, text) in [
        (WASM, "gzip, deflate, br", Some("br"), PACKED),
        (WASM, "gzip, deflate", None, PLAIN),
        (WASM, "gzip, br;q=0", None, PLAIN),
        ("/assets/app-1a2b.js", "gzip, br", None, PLAIN),
        ("/logo.svg", "gzip, br", None, PLAIN),
    ] {
        let call = Call::get(path).header("accept-encoding", accepted);
        let answer = send(server.address, &call).await;
        assert_eq!(
            answer.header("content-encoding"),
            encoding,
            "{path} {accepted}"
        );
        assert_eq!(answer.text(), text, "{path} {accepted}");
        assert_eq!(answer.header("vary"), Some("accept-encoding"), "{path}");
        if path == WASM {
            assert_eq!(answer.header("content-type"), Some("application/wasm"));
            let cache = answer.header("cache-control").unwrap();
            assert!(cache.contains("immutable"), "{cache}");
        }
    }
}

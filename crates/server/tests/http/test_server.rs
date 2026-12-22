//! A server in this process, on its own port and its own copy of the fixture.

use std::collections::HashMap;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use oi_server::Server;
use oi_server::config::{ServerSettings, env};
use oi_server::fixture::{CLOCK_MS, upstreams, write_data_dir};
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

pub(crate) fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

pub(crate) fn static_site() -> PathBuf {
    fixtures().join("parity/static-site")
}

pub(crate) struct Setup<'a> {
    pub scenario: &'a str,
    /// Besides the data directory, which is always one of the test's own.
    pub env: HashMap<String, String>,
    pub sql: &'a str,
    pub web_dir: Option<PathBuf>,
}

impl Default for Setup<'_> {
    fn default() -> Self {
        Self {
            scenario: "main",
            env: HashMap::new(),
            sql: "",
            web_dir: Some(static_site()),
        }
    }
}

pub(crate) struct TestServer {
    pub address: SocketAddr,
    stop: Option<oneshot::Sender<()>>,
    serving: JoinHandle<()>,
    _data_dir: TempDir,
}

impl TestServer {
    pub(crate) async fn start(setup: Setup<'_>) -> Self {
        let data_dir = tempfile::tempdir().unwrap();
        let fixture = fixtures().join("parity");
        write_data_dir(&fixture, setup.scenario, data_dir.path(), setup.sql).unwrap();
        let mut variables = setup.env;
        let own = data_dir.path().to_str().unwrap().to_owned();
        variables.insert(env::DATA_DIR.to_owned(), own);
        if let Some(web_dir) = setup.web_dir {
            let web_dir = web_dir.to_str().unwrap().to_owned();
            variables.insert(env::WEB_DIR.to_owned(), web_dir);
        }
        let settings = ServerSettings::read(|name| variables.get(name).cloned()).unwrap();
        let upstreams = upstreams(&fixture, setup.scenario, CLOCK_MS).unwrap();
        let server = Server::open(settings, upstreams).await.unwrap();
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let (stop, stopped) = oneshot::channel();
        let serving = tokio::spawn(server.serve(listener, async {
            let _ = stopped.await;
        }));
        Self {
            address,
            stop: Some(stop),
            serving,
            _data_dir: data_dir,
        }
    }

    /// Asks the server to stop and waits until it has.
    pub(crate) async fn stop(mut self) {
        self.stop.take().unwrap().send(()).unwrap();
        self.serving.await.unwrap();
    }
}

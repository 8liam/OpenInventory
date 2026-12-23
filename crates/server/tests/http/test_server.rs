//! A server in this process, on its own port and its own copy of the fixture.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};

use oi_server::Server;
use oi_server::config::{Password, ServerSettings};
use oi_server::fixture::{CLOCK_MS, upstreams, write_data_dir};
use tempfile::TempDir;
use tokio::net::TcpListener;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

pub(crate) fn fixtures() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures")
}

/// The password of a server that is not asked for another one, which [`crate::client`] sends.
pub(crate) const PASSWORD: &str = "hunter2";

pub(crate) struct Setup<'a> {
    pub scenario: &'a str,
    pub password: &'a str,
    pub compress: bool,
    pub sql: &'a str,
}

impl Default for Setup<'_> {
    fn default() -> Self {
        Self {
            scenario: "main",
            password: PASSWORD,
            compress: true,
            sql: "",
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
        let settings = ServerSettings {
            data_dir: data_dir.path().to_owned(),
            password: Password::new(setup.password.to_owned()),
            compress: setup.compress,
        };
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

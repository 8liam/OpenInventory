use super::supervisor::{Ended, SERVER_RESTART, keep_alive, stopped};
use oi_server::config::{ServerSettings, SettingsError};
use oi_server::http::Fetch;
use oi_server::{Server, Upstreams, UpstreamsError};
use std::net::{Ipv4Addr, SocketAddr};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::net::TcpListener;
use tokio::runtime::{Handle, Runtime};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::timeout;

const SETTINGS_FILE: &str = "app-settings.json";
const STARTUP_TIMEOUT: Duration = Duration::from_secs(20);

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error(transparent)]
    Settings(#[from] SettingsError),
    #[error(transparent)]
    Upstreams(#[from] UpstreamsError),
    #[error(transparent)]
    Server(#[from] oi_server::StartError),
    #[error("cannot start the server's threads or its port: {0}")]
    Io(#[from] std::io::Error),
    #[error("Timed out waiting for the server to start")]
    TimedOut,
}

/// The file with the interface's stored choices.
pub fn settings_file(data_dir: &Path) -> PathBuf {
    data_dir.join(SETTINGS_FILE)
}

/// The server on its own threads, reachable from this machine only.
pub struct RunningServer {
    pub(super) address: SocketAddr,
    pub(super) settings_file: PathBuf,
    /// The internet as the server has it, for the pictures the interface loads itself.
    pub(super) http: Arc<dyn Fetch>,
    runtime: Runtime,
    /// Turned true to stop the server.
    stop: watch::Sender<bool>,
    serving: JoinHandle<()>,
    #[cfg(feature = "fixture")]
    crash: Arc<tokio::sync::Notify>,
}

/// Everything needed to start the server, as often as it takes.
struct Launcher {
    settings: ServerSettings,
    upstreams: Upstreams,
    stop: watch::Receiver<bool>,
    #[cfg(feature = "fixture")]
    crash: Arc<tokio::sync::Notify>,
}

impl Launcher {
    /// Serves on `address` and returns the one it got, which differs when any port will do.
    async fn launch(
        &self,
        address: SocketAddr,
    ) -> Result<(SocketAddr, JoinHandle<()>), StartError> {
        let listener = TcpListener::bind(address).await?;
        let address = listener.local_addr()?;
        let opening = Server::open(self.settings.clone(), self.upstreams.clone());
        let server = timeout(STARTUP_TIMEOUT, opening)
            .await
            .map_err(|_| StartError::TimedOut)??;
        let mut stop = self.stop.clone();
        let serving = server.serve(listener, async move { stopped(&mut stop).await });
        #[cfg(feature = "fixture")]
        let serving = {
            let crash = Arc::clone(&self.crash);
            async move {
                tokio::select! {
                    () = serving => {}
                    () = crash.notified() => {}
                }
            }
        };
        Ok((address, tokio::spawn(serving)))
    }
}

impl RunningServer {
    /// Returns once the server answers. When it dies later it is started again, and `on_give_up`
    /// is called when that does not help.
    pub fn start(
        mut settings: ServerSettings,
        upstreams: Upstreams,
        on_give_up: impl FnOnce() + Send + 'static,
    ) -> Result<Self, StartError> {
        // Nothing but this window uses it, whatever the environment says for the standalone server.
        settings.password = None;
        settings.compress = false;
        let settings_file = settings_file(&settings.data_dir);
        let http = Arc::clone(&upstreams.http);
        let runtime = Runtime::new()?;
        let (stop, stopping) = watch::channel(false);
        #[cfg(feature = "fixture")]
        let crash = Arc::default();
        let launcher = Launcher {
            settings,
            upstreams,
            stop: stopping.clone(),
            #[cfg(feature = "fixture")]
            crash: Arc::clone(&crash),
        };
        // Any free port: a server the user runs beside this one keeps its own.
        let any_port = SocketAddr::from((Ipv4Addr::LOCALHOST, 0));
        let (address, first) = runtime.block_on(launcher.launch(any_port))?;
        tracing::info!("[server] listening on http://{address}");
        let serving = runtime.spawn(async move {
            // The interface keeps using the address of the first one.
            let relaunch = async || launcher.launch(address).await.map(|(_, serving)| serving);
            let ended = keep_alive(first, relaunch, SERVER_RESTART, stopping).await;
            if ended == Ended::GaveUp {
                on_give_up();
            }
        });
        Ok(Self {
            address,
            settings_file,
            http,
            runtime,
            stop,
            serving,
            #[cfg(feature = "fixture")]
            crash,
        })
    }

    pub(crate) fn handle(&self) -> Handle {
        self.runtime.handle().clone()
    }

    /// Ends the server that runs now, as a bug in it would.
    #[cfg(feature = "fixture")]
    pub fn crash(&self) {
        self.crash.notify_one();
    }

    /// Finishes what is under way and closes the database.
    pub fn stop(self) {
        self.stop.send_replace(true);
        if let Err(error) = self.runtime.block_on(self.serving) {
            tracing::error!(%error, "the server did not stop cleanly");
        }
    }
}

#[cfg(all(test, feature = "fixture"))]
mod tests {
    use super::*;
    use oi_server::config::env;
    use oi_server::fixture::{CLOCK_MS, upstreams, write_data_dir};

    #[test]
    fn only_this_machine_can_reach_the_server_whatever_the_environment_says() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/parity");
        let data_dir = tempfile::tempdir().unwrap();
        write_data_dir(&fixture, "main", data_dir.path(), "").unwrap();
        let settings = ServerSettings::read(|name| match name {
            env::HOST => Some("0.0.0.0".to_owned()),
            env::DATA_DIR => data_dir.path().to_str().map(str::to_owned),
            _ => None,
        });
        let upstreams = upstreams(&fixture, "main", CLOCK_MS).unwrap();
        let server = RunningServer::start(settings.unwrap(), upstreams, || {}).unwrap();
        assert!(server.address.ip().is_loopback(), "{}", server.address);
        server.stop();
    }
}

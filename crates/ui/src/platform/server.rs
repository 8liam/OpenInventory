use super::client::Client;
use super::supervisor::{Ended, SERVER_RESTART, keep_alive, stopped};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use hyper::header::InvalidHeaderValue;
use oi_server::config::{Password, ServerSettings, SettingsError};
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
const PASSWORD_BYTES: usize = 32;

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
    #[error("the system has no random numbers: {0}")]
    NoRandomness(#[from] getrandom::Error),
    #[error("the server's password does not fit in a request: {0}")]
    Password(#[from] InvalidHeaderValue),
    #[error("Timed out waiting for the server to start")]
    TimedOut,
}

/// The file with the interface's stored choices.
pub fn settings_file(data_dir: &Path) -> PathBuf {
    data_dir.join(SETTINGS_FILE)
}

/// One nobody can guess, for this start of the app only.
fn random_password() -> Result<Password, getrandom::Error> {
    let mut bytes = [0; PASSWORD_BYTES];
    getrandom::fill(&mut bytes)?;
    Ok(Password::new(BASE64_STANDARD.encode(bytes)))
}

/// The server on its own threads, reachable from this machine only.
pub struct RunningServer {
    pub(super) client: Client,
    #[cfg(feature = "fixture")]
    address: SocketAddr,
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
        // Only this window uses it, whatever the environment says for the web server. Every server the
        // launcher starts has the same password, so the window stays signed in.
        let password = random_password()?;
        settings.password = Some(password.clone());
        settings.always_check_host = true;
        settings.web_dir = None;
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
        let client = Client::new(address, &password)?;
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
            client,
            #[cfg(feature = "fixture")]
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

    /// Where a test can ask the server without this app's client.
    #[cfg(feature = "fixture")]
    pub const fn address(&self) -> SocketAddr {
        self.address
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

#[cfg(feature = "fixture")]
#[cfg(test)]
mod tests {
    use super::super::{Request, RequestError};
    use super::*;
    use oi_core::storage::config::storage_api::{EVENTS, STATE};
    use oi_server::config::env;
    use oi_server::fixture::{CLOCK_MS, upstreams, write_data_dir};
    use std::fs;
    use std::time::Instant;
    use tempfile::TempDir;
    use tokio::sync::Notify;

    const PATIENCE: Duration = Duration::from_secs(20);

    fn start() -> (RunningServer, TempDir) {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/parity");
        let data = tempfile::tempdir().unwrap();
        write_data_dir(&fixture, "main", data.path(), "").unwrap();
        let folder = data.path().to_str().unwrap();
        let settings =
            ServerSettings::read(|name| (name == env::DATA_DIR).then(|| folder.to_owned()));
        let upstreams = upstreams(&fixture, "main", CLOCK_MS).unwrap();
        let server = RunningServer::start(settings.unwrap(), upstreams, || {}).unwrap();
        (server, data)
    }

    fn ask(server: &RunningServer, client: &Client) -> Result<String, RequestError> {
        let request = Request {
            path: STATE.to_owned(),
            body: None,
        };
        server.runtime.block_on(client.text(request))
    }

    #[test]
    fn every_start_has_a_password_of_its_own() {
        let ((one, _one), (two, _two)) = (start(), start());
        assert!(ask(&one, &one.client).is_ok());
        assert!(ask(&two, &two.client).is_ok());
        let to_the_other = two.client.clone().at(one.address);
        let refused = ask(&one, &to_the_other);
        assert!(
            matches!(refused, Err(RequestError::Refused { status: 401, .. })),
            "{refused:?}"
        );
        for file in [one.settings_file.parent(), two.settings_file.parent()]
            .into_iter()
            .flatten()
            .flat_map(|folder| fs::read_dir(folder).unwrap())
        {
            let path = file.unwrap().path();
            let content = fs::read(&path).unwrap_or_default();
            for server in [&one, &two] {
                assert!(!server.client.is_known_from(&content), "{path:?}");
            }
        }
    }

    #[test]
    fn a_server_started_again_has_the_same_password() {
        let (server, _data) = start();
        let cut_off = server.runtime.block_on(async {
            let first = Notify::new();
            let following = server
                .client
                .follow(EVENTS.to_owned(), |_| first.notify_one());
            let crashing = async {
                first.notified().await;
                server.crash();
            };
            // A refused connection would not do: Windows tries again until the server is back.
            timeout(PATIENCE, async { tokio::join!(following, crashing) }).await
        });
        assert!(cut_off.is_ok(), "never went down");
        let crashed = Instant::now();
        while let Err(error) = ask(&server, &server.client) {
            assert!(matches!(error, RequestError::Unreachable(_)), "{error:?}");
            assert!(crashed.elapsed() < PATIENCE, "never came back");
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

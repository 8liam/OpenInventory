use oi_server::config::{ServerSettings, SettingsError};
use oi_server::http::Fetch;
use oi_server::{Server, Upstreams, UpstreamsError};
use std::net::{Ipv4Addr, SocketAddr};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::net::TcpListener;
use tokio::runtime::{Handle, Runtime};
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

const SETTINGS_FILE: &str = "app-settings.json";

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
}

/// The server on its own threads, reachable from this machine only.
pub struct RunningServer {
    pub(super) address: SocketAddr,
    pub(super) settings_file: PathBuf,
    /// The internet as the server has it, for the pictures the interface loads itself.
    pub(super) http: Arc<dyn Fetch>,
    runtime: Runtime,
    stop: oneshot::Sender<()>,
    serving: JoinHandle<()>,
}

impl RunningServer {
    pub fn start(mut settings: ServerSettings, upstreams: Upstreams) -> Result<Self, StartError> {
        // Nothing but this window uses it, whatever the environment says for the web server.
        settings.password = None;
        settings.web_dir = None;
        settings.compress = false;
        let settings_file = settings.data_dir.join(SETTINGS_FILE);
        let http = Arc::clone(&upstreams.http);
        let runtime = Runtime::new()?;
        let (server, listener) = runtime.block_on(async {
            let server = Server::open(settings, upstreams).await?;
            // Any free port: a server the user runs beside this one keeps its own.
            let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).await?;
            Ok::<_, StartError>((server, listener))
        })?;
        let address = listener.local_addr()?;
        let (stop, stopped) = oneshot::channel();
        let serving = runtime.spawn(server.serve(listener, async {
            // An error means the sender is gone, which is a reason to stop too.
            let _ = stopped.await;
        }));
        Ok(Self {
            address,
            settings_file,
            http,
            runtime,
            stop,
            serving,
        })
    }

    pub(crate) fn handle(&self) -> Handle {
        self.runtime.handle().clone()
    }

    /// Finishes what is under way and closes the database.
    pub fn stop(self) {
        // Fails only if it has stopped already.
        let _ = self.stop.send(());
        if let Err(error) = self.runtime.block_on(self.serving) {
            tracing::error!(%error, "the server did not stop cleanly");
        }
    }
}

//! `openinventory`: the server by itself, for development and CI. The desktop app does not start it.
//! It is configured through `OPENINVENTORY_*`.

mod cli;
mod healthcheck;

use std::io::IsTerminal;
use std::process::ExitCode;

use oi_server::config::{ServerSettings, SettingsError, exit_code};
use oi_server::{Server, StartError, Upstreams, UpstreamsError};
use tokio::net::TcpListener;
use tracing::Level;

use cli::{Command, UsageError};

#[derive(Debug, thiserror::Error)]
enum RunError {
    #[error(transparent)]
    Usage(#[from] UsageError),
    #[error(transparent)]
    Settings(#[from] SettingsError),
    #[error(transparent)]
    Upstreams(#[from] UpstreamsError),
    #[error(transparent)]
    Start(#[from] StartError),
    #[error(transparent)]
    Health(#[from] healthcheck::Unhealthy),
    #[error("cannot listen on {address}: {source}")]
    Listen {
        address: String,
        source: std::io::Error,
    },
    #[error("cannot wait for signals: {0}")]
    Signals(std::io::Error),
    #[cfg(feature = "fixture")]
    #[error(transparent)]
    Fixture(#[from] cli::fixture::FixtureRunError),
}

#[tokio::main]
async fn main() -> ExitCode {
    // What is logged never holds a token: they sit in types that print as hidden.
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_ansi(std::io::stdout().is_terminal())
        .init();
    match run().await {
        Ok(()) => ExitCode::from(exit_code::CLEAN),
        Err(error) => {
            eprintln!("[openinventory] {error}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<(), RunError> {
    let command = cli::from_env()?;
    let settings = ServerSettings::from_env()?;
    let upstreams = match command {
        Command::Healthcheck => return Ok(healthcheck::check(&settings.host, settings.port)?),
        Command::Serve => Upstreams::real()?,
        #[cfg(feature = "fixture")]
        Command::Fixture(options) => cli::fixture::prepare(&options, &settings)?,
    };
    serve(settings, upstreams).await
}

async fn serve(settings: ServerSettings, upstreams: Upstreams) -> Result<(), RunError> {
    let (host, port) = (settings.host.clone(), settings.port);
    let data_dir = settings.data_dir.clone();
    let server = Server::open(settings, upstreams).await?;
    let shutdown = shutdown_signal().map_err(RunError::Signals)?;
    let listener = TcpListener::bind((host.as_str(), port)).await;
    let listener = listener.map_err(|source| RunError::Listen {
        address: format!("{host}:{port}"),
        source,
    })?;
    tracing::info!(
        "[openinventory] listening on http://{host}:{port} (data: {})",
        data_dir.display()
    );
    server.serve(listener, shutdown).await;
    Ok(())
}

/// Resolves on the first request to stop. A second one ends the process at once.
fn shutdown_signal() -> std::io::Result<impl Future<Output = ()>> {
    let mut signals = Signals::new()?;
    Ok(async move {
        signals.next().await;
        tokio::spawn(async move {
            signals.next().await;
            tracing::warn!("[openinventory] second signal, forcing exit");
            std::process::exit(i32::from(exit_code::FORCED));
        });
    })
}

#[cfg(unix)]
struct Signals {
    interrupt: tokio::signal::unix::Signal,
    terminate: tokio::signal::unix::Signal,
}

#[cfg(unix)]
impl Signals {
    fn new() -> std::io::Result<Self> {
        use tokio::signal::unix::{SignalKind, signal};
        Ok(Self {
            interrupt: signal(SignalKind::interrupt())?,
            terminate: signal(SignalKind::terminate())?,
        })
    }

    async fn next(&mut self) {
        tokio::select! {
            _ = self.interrupt.recv() => {}
            _ = self.terminate.recv() => {}
        }
    }
}

#[cfg(windows)]
struct Signals {
    interrupt: tokio::signal::windows::CtrlC,
    close: tokio::signal::windows::CtrlClose,
}

#[cfg(windows)]
impl Signals {
    fn new() -> std::io::Result<Self> {
        use tokio::signal::windows::{ctrl_c, ctrl_close};
        Ok(Self {
            interrupt: ctrl_c()?,
            close: ctrl_close()?,
        })
    }

    async fn next(&mut self) {
        tokio::select! {
            _ = self.interrupt.recv() => {}
            _ = self.close.recv() => {}
        }
    }
}

//! The OpenInventory server, run inside this process on a local port kept across launches.

pub mod port;
mod supervisor;

use std::io;
use std::path::{Path, PathBuf};

use oi_server::config::{ServerSettings, SettingsError, env};
use oi_server::{Server, StartError, Upstreams, UpstreamsError};
use tokio::sync::watch;
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::config::{DATA_FOLDER, SERVER_HOST, SERVER_RESTART, STARTUP_TIMEOUT};
use port::ClaimedPort;
pub use supervisor::{Ended, RestartPolicy};
use supervisor::{keep_alive, stopped};

#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    #[error("the port could not be used: {0}")]
    Port(#[from] io::Error),
    #[error(transparent)]
    Upstreams(#[from] UpstreamsError),
    #[error(transparent)]
    Start(#[from] StartError),
    #[error("Timed out waiting for the server to start")]
    TimedOut,
}

/// Everything needed to start the server, as often as it takes.
pub struct LocalServer {
    settings: ServerSettings,
    port: ClaimedPort,
}

/// The settings the Electron app gave its server: the environment's, with the parts that make it
/// this app's own server fixed.
fn settings(
    port: u16,
    user_data: &Path,
    web_dir: PathBuf,
    variable: impl Fn(&str) -> Option<String>,
) -> Result<ServerSettings, SettingsError> {
    let from_environment = ServerSettings::read(|name| match name {
        env::PORT => None,
        // Any value: it is replaced below, and without one a home folder is looked for.
        env::DATA_DIR => Some(String::new()),
        name => variable(name),
    })?;
    Ok(ServerSettings {
        host: SERVER_HOST.to_owned(),
        port,
        data_dir: user_data.join(DATA_FOLDER),
        web_dir: Some(web_dir),
        compress: false,
        ..from_environment
    })
}

impl LocalServer {
    pub fn new(
        port: ClaimedPort,
        user_data: &Path,
        web_dir: PathBuf,
    ) -> Result<Self, SettingsError> {
        let variable = |name: &str| Some(std::env::var_os(name)?.to_string_lossy().into_owned());
        Ok(Self {
            settings: settings(port.port, user_data, web_dir, variable)?,
            port,
        })
    }

    /// Starts a server that answers until `stop` turns true.
    async fn launch(&self, mut stop: watch::Receiver<bool>) -> Result<JoinHandle<()>, LaunchError> {
        // A copy, so that the port stays this app's own when a server dies.
        let listener = self.port.listener.try_clone()?;
        listener.set_nonblocking(true)?;
        let listener = tokio::net::TcpListener::from_std(listener)?;
        let opening = Server::open(self.settings.clone(), Upstreams::real()?);
        let server = timeout(STARTUP_TIMEOUT, opening)
            .await
            .map_err(|_| LaunchError::TimedOut)??;
        Ok(tokio::spawn(async move {
            server
                .serve(listener, async move { stopped(&mut stop).await })
                .await;
        }))
    }

    /// Runs the server until `stop` turns true. A first start that fails is an error; a server
    /// that dies later is restarted. `on_serving` runs once, when the first one answers.
    pub async fn run(
        self,
        stop: watch::Receiver<bool>,
        on_serving: impl FnOnce(),
    ) -> Result<Ended, LaunchError> {
        let mut quitting = stop.clone();
        let first = tokio::select! {
            biased;
            () = stopped(&mut quitting) => return Ok(Ended::Stopped),
            first = self.launch(stop.clone()) => first?,
        };
        tracing::info!("[server] serving on port {}", self.settings.port);
        on_serving();
        let launch = || self.launch(stop.clone());
        Ok(keep_alive(first, launch, SERVER_RESTART, stop.clone()).await)
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::time::Duration;

    use super::*;

    #[test]
    fn the_environment_cannot_move_the_server_but_can_lock_it() {
        let variable = |name: &str| {
            let value = match name {
                "OPENINVENTORY_HOST" => "0.0.0.0",
                "OPENINVENTORY_PORT" => "not a port",
                "OPENINVENTORY_DATA_DIR" => "/elsewhere",
                "OPENINVENTORY_WEB_DIR" => "/elsewhere/web",
                "OPENINVENTORY_COMPRESSION" => "on",
                "OPENINVENTORY_PASSWORD" => "hunter2",
                _ => return None,
            };
            Some(value.to_owned())
        };
        let settings = settings(4321, Path::new("/user"), "/app/web".into(), variable).unwrap();
        assert_eq!(settings.host, "127.0.0.1");
        assert_eq!(settings.port, 4321);
        assert_eq!(settings.data_dir, Path::new("/user").join("data"));
        assert_eq!(settings.web_dir.as_deref(), Some(Path::new("/app/web")));
        assert!(!settings.compress);
        assert_eq!(settings.password.as_deref(), Some("hunter2"));
    }

    #[tokio::test]
    async fn a_first_start_that_fails_is_an_error_and_not_retried() {
        let user_data = tempfile::tempdir().unwrap();
        // The database's folder cannot be made where there is a file.
        std::fs::write(user_data.path().join("data"), "").unwrap();
        let port = port::claim(user_data.path(), Duration::ZERO).await.unwrap();
        let server = LocalServer::new(port, user_data.path(), "web".into()).unwrap();
        let (_stop, stopping) = watch::channel(false);
        let failed = server.run(stopping, || panic!("it did not start")).await;
        assert!(
            matches!(failed, Err(LaunchError::Start(StartError::Db(_)))),
            "{failed:?}"
        );
    }

    /// What a restart relies on: the next server listens on the same port, and a request made
    /// while there is none is answered by it.
    #[tokio::test]
    async fn a_port_outlives_the_server_that_used_it() {
        let held = TcpListener::bind((SERVER_HOST, 0)).unwrap();
        let address = held.local_addr().unwrap();
        let copy = || {
            let listener = held.try_clone().unwrap();
            listener.set_nonblocking(true).unwrap();
            tokio::net::TcpListener::from_std(listener).unwrap()
        };

        let first = copy();
        let _request = TcpStream::connect(address).unwrap();
        first.accept().await.unwrap();
        drop(first);

        let waiting = std::thread::spawn(move || {
            let mut request = TcpStream::connect(address).unwrap();
            let mut answer = String::new();
            request.read_to_string(&mut answer).unwrap();
            answer
        });
        let (stream, _) = copy().accept().await.unwrap();
        let mut stream = stream.into_std().unwrap();
        stream.set_nonblocking(false).unwrap();
        stream.write_all(b"second").unwrap();
        drop(stream);
        assert_eq!(waiting.join().unwrap(), "second");
    }
}

//! The port the server listens on, kept across launches.

use std::io;
use std::net::TcpListener;
use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tokio::time::{Instant, sleep};

use crate::config::{SERVER_HOST, server_port};

const ANY_PORT: u16 = 0;
const RETRY_DELAY: Duration = Duration::from_millis(100);

#[derive(Debug, Serialize, Deserialize)]
struct PortFile {
    port: u16,
}

/// The app's port, held from here on so that nothing else can take it while the server starts.
#[derive(Debug)]
pub struct ClaimedPort {
    pub listener: TcpListener,
    pub port: u16,
}

fn listen(port: u16) -> io::Result<ClaimedPort> {
    let listener = TcpListener::bind((SERVER_HOST, port))?;
    let port = listener.local_addr()?.port();
    Ok(ClaimedPort { listener, port })
}

async fn listen_within(port: u16, patience: Duration) -> io::Result<ClaimedPort> {
    let deadline = Instant::now() + patience;
    loop {
        match listen(port) {
            Err(_) if Instant::now() < deadline => sleep(RETRY_DELAY).await,
            settled => return settled,
        }
    }
}

fn read_saved(file: &Path) -> Option<u16> {
    let saved: PortFile = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    (saved.port >= server_port::MIN).then_some(saved.port)
}

fn save(file: &Path, port: u16) -> io::Result<()> {
    std::fs::write(file, serde_json::to_vec(&PortFile { port })?)
}

/// The page's origin includes the port, and localStorage is kept per origin, so each launch reuses
/// the saved port. If it is still busy after `patience`, this launch takes another and leaves the
/// file alone, so a one-off clash does not lose the saved origin's data.
pub async fn claim(folder: &Path, patience: Duration) -> io::Result<ClaimedPort> {
    let file = folder.join(server_port::FILE_NAME);
    if let Some(saved) = read_saved(&file) {
        return match listen_within(saved, patience).await {
            Ok(claimed) => Ok(claimed),
            Err(_) => listen(ANY_PORT),
        };
    }
    let claimed = listen(ANY_PORT)?;
    if let Err(error) = save(&file, claimed.port) {
        tracing::warn!(%error, "[server] could not save the port");
    }
    Ok(claimed)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use super::*;

    /// Claims a port as a launch does, and lets go of it again.
    async fn launch(folder: &Path) -> u16 {
        claim(folder, Duration::ZERO).await.unwrap().port
    }

    fn folder_with(content: &str) -> TempDir {
        let folder = tempfile::tempdir().unwrap();
        fs::write(folder.path().join("server-port.json"), content).unwrap();
        folder
    }

    fn saved_in(folder: &TempDir) -> String {
        fs::read_to_string(folder.path().join("server-port.json")).unwrap()
    }

    #[tokio::test]
    async fn the_first_launch_saves_its_port_and_the_next_reuses_it() {
        let folder = tempfile::tempdir().unwrap();
        let first = launch(folder.path()).await;
        assert_eq!(saved_in(&folder), format!(r#"{{"port":{first}}}"#));
        assert_eq!(launch(folder.path()).await, first);
    }

    #[tokio::test]
    async fn a_busy_saved_port_falls_back_without_overwriting_the_file() {
        let holder = listen(ANY_PORT).unwrap();
        let saved = format!(r#"{{"port":{}}}"#, holder.port);
        let folder = folder_with(&saved);
        assert_ne!(launch(folder.path()).await, holder.port);
        assert_eq!(saved_in(&folder), saved);
        let port = holder.port;
        drop(holder);
        assert_eq!(launch(folder.path()).await, port);
    }

    #[tokio::test]
    async fn a_port_that_is_let_go_of_in_time_is_waited_for() {
        let holder = listen(ANY_PORT).unwrap();
        let port = holder.port;
        let folder = folder_with(&format!(r#"{{"port":{port}}}"#));
        tokio::spawn(async move {
            sleep(Duration::from_millis(250)).await;
            drop(holder);
        });
        let claimed = claim(folder.path(), Duration::from_secs(30)).await.unwrap();
        assert_eq!(claimed.port, port);
    }

    #[tokio::test]
    async fn invalid_file_content_is_replaced() {
        for content in [
            "nonsense",
            r#"{"port":"4000"}"#,
            r#"{"port":80}"#,
            r#"{"port":70000}"#,
            "{}",
        ] {
            let folder = folder_with(content);
            let port = launch(folder.path()).await;
            assert_eq!(
                saved_in(&folder),
                format!(r#"{{"port":{port}}}"#),
                "{content}"
            );
        }
    }

    #[tokio::test]
    async fn an_unwritable_folder_still_yields_a_port() {
        let folder = folder_with("x");
        let not_a_folder = folder.path().join("server-port.json");
        assert!(launch(&not_a_folder).await > 0);
    }

    #[tokio::test]
    async fn a_claimed_port_is_only_reachable_from_this_machine() {
        let claimed = listen(ANY_PORT).unwrap();
        let address = claimed.listener.local_addr().unwrap();
        assert_eq!(address.ip().to_string(), "127.0.0.1");
    }
}

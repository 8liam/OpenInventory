//! One running app for each data folder. A second start brings the window of the first one forward
//! and ends.

use std::fs::{self, File, TryLockError};
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream};
use std::path::Path;
use std::thread::{self, sleep};
use std::time::Duration;

/// Locked by the system for as long as the process lives, so a crash leaves nothing to clean up.
const LOCK_FILE: &str = "app.lock";
/// Where the first app listens for a second start. Beside the lock, because Windows lets nobody
/// read a locked file.
const PORT_FILE: &str = "app.port";
/// What a second start says. A page in a browser can reach the port too, but it cannot start with
/// this.
const GREETING: &[u8] = b"openinventory\n";

const PATIENCE: Duration = Duration::from_secs(1);
/// The first app may have the lock and not listen yet.
const ATTEMPTS: u32 = 20;
const BETWEEN_ATTEMPTS: Duration = Duration::from_millis(100);

/// The data folder is this app's until this is dropped.
pub struct Instance {
    _lock: File,
}

pub enum Claim {
    Ours(Instance),
    /// Another app has the folder, and was asked to come forward.
    Theirs,
}

/// `started_again` is called for every later start.
pub fn claim(data_dir: &Path, started_again: impl Fn() + Send + 'static) -> io::Result<Claim> {
    fs::create_dir_all(data_dir)?;
    let lock = File::options()
        .write(true)
        .create(true)
        .truncate(false)
        .open(data_dir.join(LOCK_FILE))?;
    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            if !call_forward(data_dir) {
                tracing::warn!("[desktop] the app that is running does not answer");
            }
            return Ok(Claim::Theirs);
        }
        Err(TryLockError::Error(error)) => return Err(error),
    }
    if let Err(error) = listen(data_dir, started_again) {
        // Two apps are still impossible. The second only cannot bring this one forward.
        tracing::warn!(%error, "[desktop] cannot listen for a second start");
    }
    Ok(Claim::Ours(Instance { _lock: lock }))
}

fn listen(data_dir: &Path, started_again: impl Fn() + Send + 'static) -> io::Result<()> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    fs::write(data_dir.join(PORT_FILE), port.to_string())?;
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            if is_greeting(stream) {
                started_again();
            }
        }
    });
    Ok(())
}

fn is_greeting(mut stream: TcpStream) -> bool {
    let mut said = [0; GREETING.len()];
    let heard = stream
        .set_read_timeout(Some(PATIENCE))
        .and_then(|()| stream.read_exact(&mut said));
    heard.is_ok() && said == GREETING
}

fn call_forward(data_dir: &Path) -> bool {
    (0..ATTEMPTS).any(|attempt| {
        if attempt > 0 {
            sleep(BETWEEN_ATTEMPTS);
        }
        greet(data_dir).is_ok()
    })
}

fn greet(data_dir: &Path) -> io::Result<()> {
    let port = fs::read_to_string(data_dir.join(PORT_FILE))?;
    let port: u16 = port.parse().map_err(io::Error::other)?;
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, port));
    TcpStream::connect_timeout(&address, PATIENCE)?.write_all(GREETING)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    const SOON: Duration = Duration::from_secs(10);

    #[test]
    fn a_second_start_is_heard_by_the_first_and_does_not_get_the_folder() {
        let folder = tempfile::tempdir().unwrap();
        let data_dir = folder.path().join("not").join("there");
        let (sender, starts) = mpsc::channel();
        let first = claim(&data_dir, move || sender.send(()).unwrap()).unwrap();
        let Claim::Ours(first) = first else {
            panic!("nobody else has it");
        };
        let second = claim(&data_dir, || panic!("it is not the first")).unwrap();
        assert!(matches!(second, Claim::Theirs));
        starts.recv_timeout(SOON).unwrap();

        drop(first);
        let third = claim(&data_dir, || {}).unwrap();
        assert!(matches!(third, Claim::Ours(_)));
    }

    #[test]
    fn whatever_else_finds_the_port_is_not_a_start() {
        let folder = tempfile::tempdir().unwrap();
        let (sender, starts) = mpsc::channel();
        let _first = claim(folder.path(), move || sender.send(()).unwrap()).unwrap();
        let port: u16 = fs::read_to_string(folder.path().join("app.port"))
            .unwrap()
            .parse()
            .unwrap();
        let mut page = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
        page.write_all(b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n")
            .unwrap();
        drop(page);
        // One at a time: once this one is heard, the page has been dealt with.
        greet(folder.path()).unwrap();
        starts.recv_timeout(SOON).unwrap();
        assert!(starts.try_recv().is_err());
    }
}

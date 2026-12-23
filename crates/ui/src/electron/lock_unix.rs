//! The lock Chromium keeps in an app's folder, so that the Electron version and this one never run
//! at the same time. This is `process_singleton_posix.cc`, which Electron uses for
//! `requestSingleInstanceLock`.
//!
//! `SingletonLock` is a link that names the computer and the process, and whoever makes it has the
//! folder. `SingletonSocket` leads to a socket, where a second start says `START` and quits when it
//! hears `ACK`. So the old app ends by itself while this one runs, and this window comes forward.

use std::io::{self, Read, Write};
use std::os::unix::fs::symlink;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::thread::{self, sleep};
use std::time::Duration;
use std::{fs, process};

use tempfile::TempDir;

const LOCK: &str = "SingletonLock";
const SOCKET: &str = "SingletonSocket";
/// The same text in the app's folder and beside the socket, or Chromium takes it for another's.
const COOKIE: &str = "SingletonCookie";
/// What the Electron version's program is called on Linux, and with capitals on a Mac.
const ELECTRON_PROGRAM: &str = "openinventory";
const LINKS: [&str; 3] = [SOCKET, COOKIE, LOCK];

const START: &[u8] = b"START";
const ACK: &[u8] = b"ACK";
const LONGEST_START: u64 = 64 * 1024;
const PATIENCE: Duration = Duration::from_secs(1);

/// The app that made the lock may not have opened its socket yet.
const ATTEMPTS: u32 = 5;
const BETWEEN_ATTEMPTS: Duration = Duration::from_millis(100);

/// The folder is this app's until this is dropped.
pub struct Held {
    user_data: PathBuf,
    _socket_folder: TempDir,
}

impl Drop for Held {
    fn drop(&mut self) {
        for link in LINKS {
            if let Err(error) = fs::remove_file(self.user_data.join(link)) {
                tracing::warn!(%error, "[desktop] could not remove {link}");
            }
        }
    }
}

/// Takes the folder. `None` while the Electron app has it. `started_again` is called when somebody
/// starts the Electron app while this one has it.
pub fn hold(
    user_data: &Path,
    started_again: impl Fn() + Send + 'static,
) -> io::Result<Option<Held>> {
    let lock = user_data.join(LOCK);
    let computer = rustix::system::uname();
    let computer = computer.nodename().to_string_lossy();
    let own = format!("{computer}-{}", process::id());
    let mut attempts = ATTEMPTS;
    while let Err(error) = symlink(&own, &lock) {
        if error.kind() != io::ErrorKind::AlreadyExists {
            return Err(error);
        }
        if is_answered(user_data) {
            return Ok(None);
        }
        if attempts == 0 {
            // The socket is a temporary file, and the system may have cleared it away under an app
            // that has been open for days.
            if is_held_by_electron(&lock, &computer) {
                return Ok(None);
            }
            // Whoever made it crashed.
            fs::remove_file(&lock)?;
            continue;
        }
        attempts -= 1;
        sleep(BETWEEN_ATTEMPTS);
    }
    serve(user_data, started_again)
        .map(Some)
        .inspect_err(|_| drop(fs::remove_file(&lock)))
}

/// Whether the process that made the lock runs on this computer and is the Electron app. After a
/// crash its number may have gone to any other program, and that one has nothing to do with the
/// folder.
fn is_held_by_electron(lock: &Path, computer: &str) -> bool {
    let Ok(holder) = fs::read_link(lock) else {
        return false;
    };
    let holder = holder.to_string_lossy();
    let Some((host, pid)) = holder.rsplit_once('-') else {
        return false;
    };
    let Ok(pid) = pid.parse::<u32>() else {
        return false;
    };
    let program = (host == computer).then(|| program_of(pid)).flatten();
    program.is_some_and(|name| name.trim().eq_ignore_ascii_case(ELECTRON_PROGRAM))
}

/// The file name of the program that runs as `pid`, or its first 15 letters.
#[cfg(target_os = "linux")]
fn program_of(pid: u32) -> Option<String> {
    fs::read_to_string(format!("/proc/{pid}/comm")).ok()
}

#[cfg(not(target_os = "linux"))]
fn program_of(pid: u32) -> Option<String> {
    let pid = pid.to_string();
    let listed = process::Command::new("/bin/ps")
        .args(["-o", "ucomm=", "-p", &pid])
        .output();
    listed.ok().and_then(|ps| String::from_utf8(ps.stdout).ok())
}

fn is_answered(user_data: &Path) -> bool {
    // To where the link leads, because the path of a socket may only be about 100 bytes long.
    let socket = fs::read_link(user_data.join(SOCKET));
    socket.is_ok_and(|socket| UnixStream::connect(socket).is_ok())
}

fn serve(user_data: &Path, started_again: impl Fn() + Send + 'static) -> io::Result<Held> {
    let folder = tempfile::Builder::new()
        .prefix("openinventory-")
        .tempdir()?;
    let socket = folder.path().join(SOCKET);
    let listener = UnixListener::bind(&socket)?;
    // Any text nobody can guess. The folder's name is one.
    let cookie = folder.path().file_name().unwrap_or_default();
    symlink(cookie, folder.path().join(COOKIE))?;
    for (target, link) in [(cookie, COOKIE), (socket.as_os_str(), SOCKET)] {
        let link = user_data.join(link);
        // One of an app that crashed.
        if link.is_symlink() {
            fs::remove_file(&link)?;
        }
        symlink(target, &link)?;
    }
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            match answer(stream) {
                Ok(true) => started_again(),
                Ok(false) => {}
                Err(error) => tracing::debug!(%error, "a second start did not finish its message"),
            }
        }
    });
    Ok(Held {
        user_data: user_data.to_owned(),
        _socket_folder: folder,
    })
}

/// Whether it was a second start, and not somebody who only looked.
fn answer(mut stream: UnixStream) -> io::Result<bool> {
    stream.set_read_timeout(Some(PATIENCE))?;
    let mut message = Vec::new();
    (&stream).take(LONGEST_START).read_to_end(&mut message)?;
    let is_start = message.starts_with(START);
    if is_start {
        stream.write_all(ACK)?;
    }
    Ok(is_start)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Shutdown;
    use std::sync::mpsc;

    fn quiet() {}

    /// What the Electron app does when it is started a second time.
    fn start_electron(user_data: &Path) -> String {
        let socket = fs::read_link(user_data.join("SingletonSocket")).unwrap();
        let cookie = fs::read_link(user_data.join("SingletonCookie")).unwrap();
        let beside = fs::read_link(socket.with_file_name("SingletonCookie")).unwrap();
        assert_eq!(cookie, beside);
        let mut stream = UnixStream::connect(socket).unwrap();
        stream.write_all(b"START\0/home\0openinventory").unwrap();
        stream.shutdown(Shutdown::Write).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    }

    #[test]
    fn the_electron_app_is_turned_away_while_this_one_runs() {
        let folder = tempfile::tempdir().unwrap();
        let (sender, starts) = mpsc::channel();
        let held = hold(folder.path(), move || sender.send(()).unwrap());
        let held = held.unwrap().unwrap();
        let lock = fs::read_link(folder.path().join("SingletonLock")).unwrap();
        let own = format!("-{}", process::id());
        assert!(lock.to_str().unwrap().ends_with(&own), "{lock:?}");
        // Somebody who only looks is no start.
        assert!(is_answered(folder.path()));
        assert_eq!(start_electron(folder.path()), "ACK");
        starts.recv_timeout(Duration::from_secs(10)).unwrap();
        assert!(starts.try_recv().is_err());
        drop(held);
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_folder_in_use_is_left_alone_until_it_is_free() {
        let folder = tempfile::tempdir().unwrap();
        let theirs = hold(folder.path(), quiet).unwrap().unwrap();
        assert!(hold(folder.path(), quiet).unwrap().is_none());
        assert_eq!(start_electron(folder.path()), "ACK");
        drop(theirs);
        assert!(hold(folder.path(), quiet).unwrap().is_some());
    }

    #[test]
    fn what_a_crash_leaves_is_taken_over() {
        let folder = tempfile::tempdir().unwrap();
        let dead = folder.path().join("dead");
        drop(UnixListener::bind(&dead).unwrap());
        symlink("computer-1", folder.path().join("SingletonLock")).unwrap();
        symlink("cookie", folder.path().join("SingletonCookie")).unwrap();
        symlink(&dead, folder.path().join("SingletonSocket")).unwrap();
        let _held = hold(folder.path(), quiet).unwrap().unwrap();
        assert_eq!(start_electron(folder.path()), "ACK");
    }

    /// This test program under another name. It runs until it is killed.
    struct Program {
        process: process::Child,
        _folder: TempDir,
    }

    impl Program {
        fn start(name: &str) -> Self {
            let own = std::env::current_exe().unwrap();
            // Beside it, because a file can only have a second name on the same disk.
            let folder = tempfile::tempdir_in(own.parent().unwrap()).unwrap();
            let program = folder.path().join(name);
            fs::hard_link(own, &program).unwrap();
            let process = process::Command::new(program)
                .args(["--exact", "--ignored"])
                .arg("electron::lock::tests::waits_to_be_killed")
                .stdout(process::Stdio::null())
                .spawn();
            Self {
                process: process.unwrap(),
                _folder: folder,
            }
        }

        fn kill(&mut self) {
            self.process.kill().unwrap();
            self.process.wait().unwrap();
        }
    }

    impl Drop for Program {
        fn drop(&mut self) {
            let _ = self.process.kill();
            let _ = self.process.wait();
        }
    }

    #[test]
    #[ignore = "started by the tests below as a program of its own"]
    fn waits_to_be_killed() {
        sleep(Duration::from_secs(60));
    }

    fn this_computer() -> String {
        let computer = rustix::system::uname();
        computer.nodename().to_string_lossy().into_owned()
    }

    /// Whether a folder that `pid` on `host` has locked, without a socket, can be had.
    fn is_free(host: &str, pid: u32) -> bool {
        let folder = tempfile::tempdir().unwrap();
        symlink(format!("{host}-{pid}"), folder.path().join(LOCK)).unwrap();
        symlink("/tmp/cleared-away", folder.path().join(SOCKET)).unwrap();
        hold(folder.path(), quiet).unwrap().is_some()
    }

    #[test]
    fn an_electron_app_whose_socket_is_gone_still_has_its_folder() {
        for name in ["OpenInventory", "openinventory"] {
            let mut electron = Program::start(name);
            let pid = electron.process.id();
            assert!(!is_free(&this_computer(), pid), "{name}");
            assert!(is_free("another-computer", pid), "{name} elsewhere");
            electron.kill();
            assert!(is_free(&this_computer(), pid), "{name} has ended");
        }
    }

    #[test]
    fn a_process_number_that_went_to_another_program_holds_nothing() {
        for name in ["something-else", "openinventory-app"] {
            let other = Program::start(name);
            assert!(is_free(&this_computer(), other.process.id()), "{name}");
        }
        assert!(is_free(&this_computer(), process::id()));
    }

    #[test]
    fn a_folder_that_cannot_be_written_is_an_error() {
        let folder = tempfile::tempdir().unwrap();
        assert!(hold(&folder.path().join("missing"), quiet).is_err());
    }
}

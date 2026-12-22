//! Starting and ending the app: what is said when it cannot start, the old Electron app and its
//! settings, a second start, and the keys of the menu.

use crate::harness::Probe;
use gpui::{AnyWindowHandle, TestAppContext};
use oi_core::accounts::config::{ALL_ACCOUNTS, SELECTED_ACCOUNT_STORAGE_KEY};
use oi_server::config::{ServerSettings, env};
use oi_server::fixture::{CLOCK_MS, upstreams, write_data_dir};
use oi_ui::app::{Launch, Outside, WorldError, is_quitting, react, set_up, start};
use oi_ui::platform::RunningServer;
use rusty_leveldb::{DB, Options};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};
use tempfile::TempDir;

mod updates;

const NOT_STARTED: &str = "OpenInventory could not start its local server.";
const STOPPED: &str =
    "The local server stopped and could not be restarted. OpenInventory will close.";
const STILL_OPEN: &str = "The previous version of OpenInventory is still open.";
/// What the old app was set to. Without its settings the first account is in view.
const EVERYONE: &str = "2 accounts · All connected";
const PATIENCE: Duration = Duration::from_secs(60);

/// An Electron app's folder with the accounts of the fixture in it.
struct Folder(TempDir);

impl Folder {
    fn new() -> Self {
        let folder = Self(tempfile::tempdir().unwrap());
        write_data_dir(&fixture(), "main", &folder.data(), "").unwrap();
        folder
    }

    fn path(&self) -> &Path {
        self.0.path()
    }

    fn data(&self) -> PathBuf {
        self.path().join("data")
    }

    fn launch(&self) -> Launch {
        launch(&self.data(), Some(self.path().to_owned()))
    }

    /// Stores the chosen account, as Chromium does. Without the `META:` record the database counts as
    /// damaged, and nothing is brought over.
    fn choose_account(&self) {
        let origin = "http://127.0.0.1:41740";
        let database = self.path().join("Local Storage").join("leveldb");
        fs::create_dir_all(&database).unwrap();
        let mut database = DB::open(database, Options::default()).unwrap();
        let key = format!("_{origin}\0\u{1}{SELECTED_ACCOUNT_STORAGE_KEY}");
        for (key, value) in [
            ("VERSION".to_owned(), "1".to_owned()),
            (format!("META:{origin}"), "\u{8}\u{1}".to_owned()),
            (key, format!("\u{1}{ALL_ACCOUNTS}")),
        ] {
            database.put(key.as_bytes(), value.as_bytes()).unwrap();
        }
        database.flush().unwrap();
        database.close().unwrap();
        fs::write(self.path().join("server-port.json"), r#"{"port":41740}"#).unwrap();
    }
}

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/parity")
}

fn launch(data_dir: &Path, electron: Option<PathBuf>) -> Launch {
    let own = data_dir.to_str().unwrap();
    let settings = ServerSettings::read(|name| (name == env::DATA_DIR).then(|| own.to_owned()));
    Launch {
        settings: settings.unwrap(),
        electron,
        upstreams: upstreams(&fixture(), "main", CLOCK_MS).unwrap(),
        updates: Box::new(|_| None),
    }
}

fn run(world: Result<Launch, WorldError>, cx: &TestAppContext) {
    // The server works on its own threads, and in its own time.
    cx.executor().allow_parking();
    cx.update(|cx| {
        cx.set_reduce_motion(true);
        set_up(Vec::new(), cx);
        start(world, cx);
    });
}

fn until<T>(
    what: &str,
    cx: &mut TestAppContext,
    mut look: impl FnMut(&mut TestAppContext) -> Option<T>,
) -> T {
    let started = Instant::now();
    while started.elapsed() < PATIENCE {
        cx.executor().advance_clock(Duration::from_millis(50));
        cx.run_until_parked();
        if let Some(found) = look(cx) {
            return found;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("{what:?} never came, on screen: {:#?}", on_screen(cx))
}

/// The texts in each window.
fn on_screen(cx: &TestAppContext) -> Vec<Vec<String>> {
    let windows = cx.windows().into_iter();
    windows
        .map(|window| Probe::new(window, cx).drawn())
        .collect()
}

fn showing(text: &str, cx: &TestAppContext) -> Option<AnyWindowHandle> {
    let windows = cx.windows();
    windows.into_iter().find(|window| {
        let mut probe = Probe::new(*window, cx);
        probe.settle();
        probe.find(text).is_some()
    })
}

fn wait_for(text: &str, cx: &mut TestAppContext) -> Probe {
    let window = until(text, cx, |cx| showing(text, cx));
    Probe::new(window, cx)
}

fn quitting(cx: &TestAppContext) -> bool {
    cx.read(is_quitting)
}

/// Where the keys go, for when they do nothing.
fn focus(notice: &mut Probe) -> String {
    notice.cx.update(|window, cx| {
        let focused = window.focused(cx);
        let stop = focused
            .as_ref()
            .map(|focus| (focus.tab_index, focus.tab_stop));
        let active = window.is_window_active();
        format!("focus (tab index, stop) {stop:?} in an active window: {active}")
    })
}

/// The Electron app as far as its folder can tell.
#[cfg(unix)]
struct OldApp {
    folder: PathBuf,
    _socket: std::os::unix::net::UnixListener,
}

#[cfg(unix)]
impl OldApp {
    fn open(folder: &Folder) -> Self {
        use std::os::unix::fs::symlink;
        let folder = folder.path().to_owned();
        let socket = folder.join("socket");
        let listener = std::os::unix::net::UnixListener::bind(&socket).unwrap();
        symlink(&socket, folder.join("SingletonSocket")).unwrap();
        symlink("computer-1", folder.join("SingletonLock")).unwrap();
        Self {
            folder,
            _socket: listener,
        }
    }

    fn quit(self) {
        for name in ["SingletonLock", "SingletonSocket", "socket"] {
            fs::remove_file(self.folder.join(name)).unwrap();
        }
    }
}

#[cfg(windows)]
struct OldApp(fs::File);

#[cfg(windows)]
impl OldApp {
    fn open(folder: &Folder) -> Self {
        use std::os::windows::fs::OpenOptionsExt;
        let mut options = fs::File::options();
        let options = options.write(true).create(true).share_mode(1);
        // Gone with the process that had it open.
        let options = options.custom_flags(0x0400_0000);
        Self(options.open(folder.path().join("lockfile")).unwrap())
    }

    fn quit(self) {
        drop(self.0);
    }
}

#[gpui::test]
fn a_start_that_fails_says_why_and_quits_once_it_is_read(cx: &mut TestAppContext) {
    run(Err(WorldError::Usage), cx);
    let mut notice = wait_for(NOT_STARTED, cx);
    notice.shows(&["usage: openinventory-app", "OK"]);
    assert!(!quitting(cx));
    notice.click("OK");
    assert!(quitting(cx));
}

#[gpui::test]
fn a_data_folder_that_cannot_be_opened_is_a_failed_start(cx: &mut TestAppContext) {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("file");
    fs::write(&file, "").unwrap();
    run(Ok(launch(&file, None)), cx);
    let mut notice = wait_for(NOT_STARTED, cx);
    let focus = focus(&mut notice);
    notice.press("escape");
    assert!(quitting(cx), "Escape did nothing, with {focus} before");
}

#[gpui::test]
fn a_server_that_is_gone_for_good_is_said(cx: &mut TestAppContext) {
    let folder = Folder::new();
    run(Ok(folder.launch()), cx);
    wait_for("Dashboard", cx);
    cx.update(|cx| react(Outside::ServerGaveUp, cx));
    let mut notice = wait_for(STOPPED, cx);
    assert!(!quitting(cx));
    let focus = focus(&mut notice);
    notice.strike("enter");
    assert!(quitting(cx), "Enter did nothing, with {focus} before");
}

/// Four times in a row is once more than it is started again.
#[test]
fn a_server_that_keeps_dying_is_given_up() {
    let folder = Folder::new();
    let Launch {
        settings,
        upstreams,
        ..
    } = folder.launch();
    let (sender, given_up) = channel();
    let server = RunningServer::start(settings, upstreams, move || sender.send(()).unwrap());
    let server = server.unwrap();
    let started = Instant::now();
    while given_up.recv_timeout(Duration::from_millis(100)).is_err() {
        assert!(started.elapsed() < PATIENCE, "still started again");
        server.crash();
    }
    // Three pauses of half a second.
    let took = started.elapsed();
    assert!(took > Duration::from_millis(1500), "after {took:?}");
}

#[gpui::test]
fn the_first_window_has_the_settings_of_the_electron_app(cx: &mut TestAppContext) {
    let folder = Folder::new();
    folder.choose_account();
    run(Ok(folder.launch()), cx);
    wait_for(EVERYONE, cx);
    assert_eq!(cx.windows().len(), 1);

    // Nobody can have the folder until the app has ended.
    let lock = fs::File::open(folder.data().join("app.lock")).unwrap();
    assert!(lock.try_lock().is_err());
    cx.quit();
    lock.try_lock().unwrap();
    for left in ["SingletonLock", "SingletonSocket", "lockfile"] {
        assert!(!folder.path().join(left).is_symlink());
        assert!(!folder.path().join(left).exists());
    }
}

#[gpui::test]
fn the_app_waits_for_the_old_one_and_opens_when_it_is_gone(cx: &mut TestAppContext) {
    let folder = Folder::new();
    folder.choose_account();
    let old = OldApp::open(&folder);
    run(Ok(folder.launch()), cx);
    let mut notice = wait_for(STILL_OPEN, cx);
    notice.shows(&["Cancel"]);
    assert_eq!(cx.windows().len(), 1);
    // Its settings are not touched while it can still change them.
    assert!(!folder.data().join("app-settings.json").exists());
    old.quit();
    wait_for(EVERYONE, cx);
    assert_eq!(cx.windows().len(), 1, "the message is gone");
    assert!(!quitting(cx));
}

#[gpui::test]
fn the_user_can_keep_the_old_app_instead(cx: &mut TestAppContext) {
    let folder = Folder::new();
    let old = OldApp::open(&folder);
    run(Ok(folder.launch()), cx);
    let mut notice = wait_for(STILL_OPEN, cx);
    notice.click("Cancel");
    assert!(quitting(cx));
    old.quit();
    cx.executor().advance_clock(Duration::from_secs(5));
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 1, "nothing opens any more");
}

#[gpui::test]
fn a_second_start_brings_the_first_window_forward_and_ends(cx: &mut TestAppContext) {
    let folder = Folder::new();
    run(Ok(folder.launch()), cx);
    let mut first = wait_for("Dashboard", cx);
    first.cx.deactivate_window();
    assert!(cx.update(|cx| cx.active_window()).is_none());

    let mut second = cx.new_app();
    run(Ok(folder.launch()), &second);
    until("the end", &mut second, |cx| quitting(cx).then_some(()));
    assert!(second.windows().is_empty());
    until("the first window", cx, |cx| {
        cx.update(|cx| cx.active_window())
    });
    assert!(!quitting(cx));
    second.quit();
}

#[gpui::test]
fn closing_the_window_quits(cx: &mut TestAppContext) {
    let folder = Folder::new();
    run(Ok(folder.launch()), cx);
    let app = wait_for("Dashboard", cx);
    drop(app);
    cx.simulate_keystrokes(cx.windows()[0], "secondary-w");
    assert!(cx.windows().is_empty());
    assert!(quitting(cx));
}

#[gpui::test]
fn the_menus_keys_work_in_every_window(cx: &mut TestAppContext) {
    run(Err(WorldError::Usage), cx);
    let mut notice = wait_for(NOT_STARTED, cx);
    let full_screen = if cfg!(target_os = "macos") {
        "ctrl-cmd-f"
    } else {
        "f11"
    };
    notice.press(full_screen);
    assert!(notice.cx.update(|window, _| window.is_fullscreen()));
    notice.press("secondary-q");
    // On Windows that is Alt+F4, which is the system's.
    assert_eq!(quitting(cx), !cfg!(windows));
}

#[cfg(target_os = "macos")]
#[gpui::test]
fn the_menu_bar_has_the_entries_of_the_electron_app(cx: &mut TestAppContext) {
    use gpui::OwnedMenuItem;
    run(Err(WorldError::Usage), cx);
    let menus = cx.update(|cx| cx.get_menus()).unwrap();
    let entries = menus.iter().map(|menu| {
        let names = menu.items.iter().filter_map(|item| match item {
            OwnedMenuItem::Action { name, .. } => Some(name.as_str()),
            _ => None,
        });
        format!("{}: {}", menu.name, names.collect::<Vec<_>>().join(", "))
    });
    assert_eq!(
        entries.collect::<Vec<_>>(),
        [
            "OpenInventory: Hide OpenInventory, Hide Others, Show All, Quit OpenInventory",
            "File: Close Window",
            "Edit: Undo, Redo, Cut, Copy, Paste, Select All",
            "View: Toggle Full Screen",
            "Window: Minimize, Zoom",
        ]
    );
}

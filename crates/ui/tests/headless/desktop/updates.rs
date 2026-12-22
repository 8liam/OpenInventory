//! When the updater starts and what has ended before it installs something. What it says and does is
//! in `../updates.rs`.

use super::*;
use futures::FutureExt;
use futures::future::{pending, ready};
use oi_ui::platform::LocalFuture;
use oi_ui::updates::github::UpdateError;
use oi_ui::updates::install::{InstallError, Moment, Next};
use oi_ui::updates::manifest::Package;
use oi_ui::updates::store::Stored;
use oi_ui::updates::{Found, Outside as UpdateSource};
use semver::Version;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use tokio::runtime::Handle;

const READY: &str = "Update ready";
/// Many looks at the old app, but fewer than the 128 its socket takes when nobody answers.
const A_WHILE: Duration = Duration::from_secs(10);
const SIX_HOURS: Duration = Duration::from_secs(6 * 60 * 60);

/// What an installer finds of the app that starts it.
#[derive(Debug, PartialEq, Eq)]
struct Install {
    moment: Moment,
    server_runs: bool,
    folder_is_taken: bool,
}

struct Release {
    server: Handle,
    data: PathBuf,
    /// The check that finds it. Those before find nothing, and those after never end.
    found_by: usize,
    checks: Cell<usize>,
    installs: RefCell<Vec<Install>>,
}

impl UpdateSource for Release {
    fn look(&self) -> LocalFuture<Result<Option<Found>, UpdateError>> {
        let check = self.checks.get() + 1;
        self.checks.set(check);
        if check > self.found_by {
            return pending().boxed_local();
        }
        let package = Package {
            name: "OpenInventory-1.2.3".to_owned(),
            sha512: [0; 64],
            size: 1,
        };
        let stored = Stored {
            path: "/updates/1.2.3".into(),
            package,
        };
        let found = Found::Ready(Version::new(1, 2, 3), stored);
        ready(Ok((check == self.found_by).then_some(found))).boxed_local()
    }

    fn install(&self, _: &Stored, moment: Moment) -> Result<Next, InstallError> {
        // A runtime that has ended cancels what it is given at once.
        let task = self.server.spawn(async {}).now_or_never();
        let lock = fs::File::open(self.data.join("app.lock")).unwrap();
        self.installs.borrow_mut().push(Install {
            moment,
            server_runs: !matches!(task, Some(Err(_))),
            folder_is_taken: lock.try_lock().is_err(),
        });
        Ok(Next::Quit)
    }
}

/// Set when the app asks for updates.
type Source = Rc<RefCell<Option<Rc<Release>>>>;

fn launch_with_updates(folder: &Folder, found_by: usize) -> (Launch, Source) {
    let source = Source::default();
    let (asked, data) = (Rc::clone(&source), folder.data());
    let launch = Launch {
        updates: Box::new(move |server| {
            let release = Rc::new(Release {
                server,
                data,
                found_by,
                checks: Cell::new(0),
                installs: RefCell::default(),
            });
            *asked.borrow_mut() = Some(Rc::clone(&release));
            Some(release)
        }),
        ..folder.launch()
    };
    (launch, source)
}

fn release(source: &Source) -> Rc<Release> {
    source.borrow().clone().unwrap()
}

#[gpui::test]
fn nothing_is_looked_for_while_the_old_app_runs(cx: &mut TestAppContext) {
    let folder = Folder::new();
    let old = OldApp::open(&folder);
    let (launch, source) = launch_with_updates(&folder, 1);
    run(Ok(launch), cx);
    wait_for(STILL_OPEN, cx);
    cx.executor().advance_clock(A_WHILE);
    cx.run_until_parked();
    assert!(source.borrow().is_none());
    old.quit();
    wait_for(READY, cx);
    assert_eq!(release(&source).checks.get(), 1);
}

#[gpui::test]
fn a_quit_ends_the_server_and_frees_the_folder_before_the_install(cx: &mut TestAppContext) {
    let folder = Folder::new();
    let (launch, source) = launch_with_updates(&folder, 1);
    run(Ok(launch), cx);
    wait_for(READY, cx).click("Later");
    let release = release(&source);
    assert!(release.installs.borrow().is_empty());
    assert!(!quitting(cx));
    cx.quit();
    let expected = Install {
        moment: Moment::Quit,
        server_runs: false,
        folder_is_taken: false,
    };
    assert_eq!(*release.installs.borrow(), [expected]);
}

/// The installer waits for the app, so the app has to end in the same way as at any other quit.
#[gpui::test]
fn restart_now_quits_in_order(cx: &mut TestAppContext) {
    let folder = Folder::new();
    let (launch, source) = launch_with_updates(&folder, 1);
    run(Ok(launch), cx);
    wait_for(READY, cx).click("Restart now");
    assert!(quitting(cx));
    cx.quit();
    let release = release(&source);
    let moments: Vec<_> = release
        .installs
        .borrow()
        .iter()
        .map(|at| at.moment)
        .collect();
    assert_eq!(moments, [Moment::Restart]);
    // The new version gets the folder and the server's threads are gone.
    assert!(matches!(
        release.server.spawn(async {}).now_or_never(),
        Some(Err(_))
    ));
    let lock = fs::File::open(folder.data().join("app.lock")).unwrap();
    lock.try_lock().unwrap();
}

#[gpui::test]
fn a_question_is_asked_in_the_apps_window_and_not_in_a_message(cx: &mut TestAppContext) {
    let folder = Folder::new();
    let (launch, source) = launch_with_updates(&folder, 2);
    run(Ok(launch), cx);
    let mut app = wait_for("Dashboard", cx);
    cx.update(|cx| react(Outside::ServerGaveUp, cx));
    wait_for(STOPPED, cx);
    cx.executor().advance_clock(SIX_HOURS);
    wait_for(READY, cx);
    // The first button has the keyboard, in the window it is in.
    app.strike("enter");
    assert_eq!(release(&source).installs.borrow().len(), 1);
}

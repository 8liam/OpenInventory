//! What the app says and does about a new version. Finding one is tested in `src/updates/tests.rs`.

use crate::harness::Stage;
use crate::harness::gallery::Gallery;
use futures::FutureExt;
use gpui::TestAppContext;
use oi_ui::platform::LocalFuture;
use oi_ui::updates::github::UpdateError;
use oi_ui::updates::install::{InstallError, Moment, Next};
use oi_ui::updates::manifest::{ManifestError, Package};
use oi_ui::updates::store::Stored;
use oi_ui::updates::{Found, Outside, start};
use semver::Version;
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::path::PathBuf;
use std::rc::Rc;
use std::time::Duration;

const READY: [&str; 5] = [
    "Update ready",
    "OpenInventory 1.2.3 has been downloaded.",
    "Restart now to install it, or it will install the next time you quit.",
    "Restart now",
    "Later",
];
const AVAILABLE: [&str; 5] = [
    "Update available",
    "OpenInventory 1.2.3 is available.",
    "Download the latest release to update.",
    "Open download page",
    "Not now",
];
const SIX_HOURS: Duration = Duration::from_secs(6 * 60 * 60);
const NEW_APP: &str = "/apps/new.AppImage";

type Outcome = Result<Option<Found>, UpdateError>;

#[derive(Default)]
struct Fake {
    /// What the next checks find, in order. Afterwards nothing.
    finds: RefCell<VecDeque<Outcome>>,
    checks: Cell<usize>,
    installed: RefCell<Vec<(PathBuf, Moment)>>,
    cannot_install: Cell<bool>,
}

impl Outside for Fake {
    fn look(&self) -> LocalFuture<Outcome> {
        self.checks.set(self.checks.get() + 1);
        let found = self.finds.borrow_mut().pop_front().unwrap_or(Ok(None));
        async move { found }.boxed_local()
    }

    fn install(&self, update: &Stored, moment: Moment) -> Result<Next, InstallError> {
        if self.cannot_install.get() {
            return Err(std::io::Error::other("the disk is full").into());
        }
        let mut installed = self.installed.borrow_mut();
        installed.push((update.path.clone(), moment));
        Ok(Next::Start(NEW_APP.into()))
    }
}

fn found(version: Version) -> Outcome {
    let package = Package {
        name: format!("OpenInventory-{version}"),
        sha512: [0; 64],
        size: 1,
    };
    let path = PathBuf::from(format!("/updates/{version}"));
    Ok(Some(Found::Ready(version, Stored { path, package })))
}

fn new_version() -> Outcome {
    found(Version::new(1, 2, 3))
}

fn failure() -> Outcome {
    Err(ManifestError::Field("version").into())
}

fn stage(
    finds: impl Into<VecDeque<Outcome>>,
    cx: &mut TestAppContext,
) -> (Stage<Gallery>, Rc<Fake>) {
    let mut stage = Gallery::stage(cx);
    let fake = Rc::new(Fake {
        finds: RefCell::new(finds.into()),
        ..Fake::default()
    });
    let outside = Rc::clone(&fake);
    stage
        .cx
        .update(|window, cx| start(outside, window.window_handle(), cx));
    stage.settle();
    (stage, fake)
}

fn installed(fake: &Fake) -> Vec<(String, Moment)> {
    let installed = fake.installed.borrow();
    let words = |(path, moment): &(PathBuf, Moment)| (path.display().to_string(), *moment);
    installed.iter().map(words).collect()
}

fn once(moment: Moment) -> Vec<(String, Moment)> {
    vec![("/updates/1.2.3".to_owned(), moment)]
}

#[gpui::test]
fn later_installs_it_when_the_app_quits(cx: &mut TestAppContext) {
    let (mut stage, fake) = stage([new_version()], cx);
    stage.shows(&READY);
    stage.click("Later");
    stage.hides(&READY);
    assert!(installed(&fake).is_empty());
    cx.quit();
    assert_eq!(installed(&fake), once(Moment::Quit));
}

#[gpui::test]
fn a_quit_without_an_answer_installs_it_too(cx: &mut TestAppContext) {
    let (mut stage, fake) = stage([new_version()], cx);
    stage.shows(&READY);
    cx.quit();
    assert_eq!(installed(&fake), once(Moment::Quit));
}

#[gpui::test]
fn restart_now_installs_it_once_and_starts_the_new_app(cx: &mut TestAppContext) {
    let restart = cx.expect_restart();
    let (mut stage, fake) = stage([new_version()], cx);
    // Enter presses the first button.
    stage.strike("enter");
    let (app, arguments) = restart.now_or_never().unwrap().unwrap();
    assert_eq!(app, Some(NEW_APP.into()));
    assert!(arguments.is_empty());
    cx.quit();
    assert_eq!(installed(&fake), once(Moment::Restart));
}

#[gpui::test]
fn an_update_that_cannot_be_installed_leaves_the_app_open(cx: &mut TestAppContext) {
    let restart = cx.expect_restart();
    let (mut stage, fake) = stage([new_version()], cx);
    fake.cannot_install.set(true);
    stage.click("Restart now");
    stage.hides(&READY);
    assert!(restart.now_or_never().is_none());
    // The end of the app is another chance.
    fake.cannot_install.set(false);
    cx.quit();
    assert_eq!(installed(&fake), once(Moment::Quit));
}

#[gpui::test]
fn a_failed_check_says_nothing_and_is_made_again(cx: &mut TestAppContext) {
    let (mut stage, fake) = stage([failure(), new_version()], cx);
    stage.hides(&READY);
    assert_eq!(fake.checks.get(), 1);
    stage.wait(SIX_HOURS - Duration::from_secs(1));
    assert_eq!(fake.checks.get(), 1);
    stage.wait(Duration::from_secs(1));
    assert_eq!(fake.checks.get(), 2);
    stage.shows(&READY);
}

#[gpui::test]
fn it_asks_again_after_later_but_never_twice_at_once(cx: &mut TestAppContext) {
    let newer = found(Version::new(1, 2, 4));
    let (mut stage, fake) = stage([new_version(), newer, new_version()], cx);
    // Nobody answers for six hours, and there is another version by then.
    stage.wait(SIX_HOURS);
    assert_eq!(fake.checks.get(), 2);
    stage.click("Later");
    stage.hides(&["Update ready"]);
    stage.wait(SIX_HOURS);
    stage.shows(&READY);
}

#[gpui::test]
fn the_newest_download_is_the_one_installed(cx: &mut TestAppContext) {
    let newer = found(Version::new(1, 2, 4));
    let (mut stage, fake) = stage([new_version(), newer, failure()], cx);
    stage.wait(SIX_HOURS);
    stage.wait(SIX_HOURS);
    cx.quit();
    let newest = ("/updates/1.2.4".to_owned(), Moment::Quit);
    assert_eq!(installed(&fake), [newest]);
}

#[gpui::test]
fn a_release_that_was_taken_back_is_not_installed(cx: &mut TestAppContext) {
    let (mut stage, fake) = stage([new_version(), Ok(None)], cx);
    stage.click("Later");
    stage.wait(SIX_HOURS);
    cx.quit();
    assert!(installed(&fake).is_empty());
}

#[gpui::test]
fn on_a_mac_it_leads_to_the_download_page(cx: &mut TestAppContext) {
    let available = || Ok(Some(Found::Available(Version::new(1, 2, 3))));
    let (mut stage, fake) = stage([available(), available()], cx);
    stage.shows(&AVAILABLE);
    stage.press("escape");
    stage.hides(&AVAILABLE);
    assert!(stage.host.opened.borrow().is_empty());
    stage.wait(SIX_HOURS);
    stage.click("Open download page");
    let page = "https://github.com/8liam/OpenInventory/releases/latest";
    assert_eq!(*stage.host.opened.borrow(), [page]);
    cx.quit();
    assert!(installed(&fake).is_empty());
}

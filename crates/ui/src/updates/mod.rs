//! Finds and installs new versions. The behaviour is that of `electron/updater.ts`: a check at the
//! start and every six hours, only in a packaged app. Windows and Linux download the new version and
//! ask when to install it; when the answer is later, it is installed as the app ends. macOS shows the
//! download page. A check that fails says nothing and is made again.

pub mod config;
pub mod fetch;
pub mod github;
pub mod install;
pub mod manifest;
pub mod store;
#[cfg(test)]
mod tests;

use crate::app::quit;
use crate::components::update_question::{Question, ask};
use crate::platform::{LocalFuture, open_link};
use config::{
    AVAILABLE_DETAIL, AVAILABLE_TITLE, CHECK_INTERVAL, DISMISS, DOWNLOAD, LATER, READY_DETAIL,
    READY_TITLE, RELEASES_PAGE, RESTART,
};
use github::UpdateError;
use gpui::{AnyWindowHandle, App, AppContext, Context, Entity};
use install::{InstallError, Moment, Next};
use oi_core::copy::brand;
use semver::Version;
use std::rc::Rc;
use store::Stored;

/// A version newer than this one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Found {
    /// Downloaded and checked, for the app to install.
    Ready(Version, Stored),
    /// For the user to download.
    Available(Version),
}

/// What updates need from outside the app, so that tests can bring their own.
pub trait Outside {
    /// The newer version, or none.
    fn look(&self) -> LocalFuture<Result<Option<Found>, UpdateError>>;
    /// Puts the update in place of this app. The app ends right after.
    fn install(&self, update: &Stored, moment: Moment) -> Result<Next, InstallError>;
}

struct Updates {
    outside: Rc<dyn Outside>,
    /// The one with the app in it, where the questions are asked. A message has another.
    window: AnyWindowHandle,
    /// What a quit installs.
    ready: Option<Stored>,
    /// There is one question at a time, however long nobody answers it.
    is_asking: bool,
}

/// Starts the checks. What has to end before an update is installed at a quit, such as the server, has
/// to be told of the quit before this: they are told in order.
pub fn start(outside: Rc<dyn Outside>, window: AnyWindowHandle, cx: &mut App) {
    let updates = cx.new(|cx| {
        Updates::check_for_ever(cx);
        Updates {
            outside,
            window,
            ready: None,
            is_asking: false,
        }
    });
    // This also keeps the updates alive for as long as the app is.
    cx.on_app_quit(move |cx| {
        install_at_quit(&updates, cx);
        std::future::ready(())
    })
    .detach();
}

fn install_at_quit(updates: &Entity<Updates>, cx: &mut App) {
    updates.update(cx, |updates, _| {
        let Some(update) = updates.ready.take() else {
            return;
        };
        if let Err(error) = updates.outside.install(&update, Moment::Quit) {
            tracing::error!(%error, "the update was not installed");
        }
    });
}

impl Updates {
    fn check_for_ever(cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            while let Ok(looking) = this.update(cx, |this, _| this.outside.look()) {
                let found = looking.await;
                if this.update(cx, |this, cx| this.take(found, cx)).is_err() {
                    return;
                }
                cx.background_executor().timer(CHECK_INTERVAL).await;
            }
        })
        .detach();
    }

    fn take(&mut self, found: Result<Option<Found>, UpdateError>, cx: &mut Context<Self>) {
        match found {
            Ok(Some(Found::Ready(version, stored))) => {
                self.ready = Some(stored);
                self.ask(ready(&version), Self::restart, cx);
            }
            Ok(Some(Found::Available(version))) => {
                let open = |_: &mut Self, cx: &mut Context<Self>| open_link(RELEASES_PAGE, cx);
                self.ask(available(&version), open, cx);
            }
            // A release that was taken back is not installed either.
            Ok(None) => self.ready = None,
            Err(error) => tracing::warn!(%error, "the check for updates failed"),
        }
    }

    fn ask(
        &mut self,
        question: Question,
        accepted: impl FnOnce(&mut Self, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.is_asking {
            return;
        }
        // Fails when the window was closed, and with it the app.
        let Ok(answer) = self
            .window
            .update(cx, |_, window, cx| ask(question, window, cx))
        else {
            return;
        };
        self.is_asking = true;
        cx.spawn(async move |this, cx| {
            let answer = answer.await;
            // Fails when the app has ended, and then there is nothing to do.
            let _ = this.update(cx, |this, cx| {
                this.is_asking = false;
                if answer.is_ok() {
                    accepted(this, cx);
                }
            });
        })
        .detach();
    }

    /// Stays open when the update cannot be installed.
    fn restart(&mut self, cx: &mut Context<Self>) {
        let Some(update) = self.ready.clone() else {
            return;
        };
        match self.outside.install(&update, Moment::Restart) {
            Ok(next) => {
                self.ready = None;
                match next {
                    Next::Quit => quit(cx),
                    Next::Start(app) => {
                        cx.set_restart_path(app);
                        cx.restart();
                    }
                }
            }
            Err(error) => tracing::error!(%error, "the update was not installed"),
        }
    }
}

fn ready(version: &Version) -> Question {
    Question {
        title: READY_TITLE.into(),
        message: format!("{} {version} has been downloaded.", brand::NAME).into(),
        detail: READY_DETAIL.into(),
        accept: RESTART.into(),
        dismiss: LATER.into(),
    }
}

fn available(version: &Version) -> Question {
    Question {
        title: AVAILABLE_TITLE.into(),
        message: format!("{} {version} is available.", brand::NAME).into(),
        detail: AVAILABLE_DETAIL.into(),
        accept: DOWNLOAD.into(),
        dismiss: DISMISS.into(),
    }
}

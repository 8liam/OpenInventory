//! From the start to the window with the app in it, and back out. The order matters: nobody else
//! may have the data before anything reads it, and the old settings have to be there before the
//! app looks for its own.

use super::config::{NOTICE_SIZE, OLD_APP_POLL, OLD_APP_QUIET_POLLS, message};
use super::outside::{Outside, listen};
use super::world::WorldError;
use super::{on_serving, window};
use crate::components::notice::{Notice, open_notice};
use crate::electron::lock;
use crate::platform::{
    Claim, Instance, NativeHost, RunningServer, StartError, StoredSettings, claim, set_host,
    settings_file,
};
use crate::updates;
use futures::channel::mpsc::UnboundedSender;
use gpui::{App, AsyncApp, Global, WindowHandle};
use oi_server::Upstreams;
use oi_server::config::ServerSettings;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use tokio::runtime::Handle;

/// Where new versions come from, asked on the server's threads. Nowhere for an app that is not a
/// package.
pub type UpdatesFrom = Box<dyn FnOnce(Handle) -> Option<Rc<dyn updates::Outside>>>;

/// What a start needs to know.
pub struct Launch {
    pub settings: ServerSettings,
    /// The Electron app's folder, when it is that app's data which gets opened.
    pub electron: Option<PathBuf>,
    pub upstreams: Upstreams,
    pub updates: UpdatesFrom,
}

/// What the app holds on to until it ends. Dropped in this order: the server lets go of the data
/// before anybody else may have it.
#[derive(Default)]
struct Running {
    quitting: bool,
    server: Option<RunningServer>,
    electron: Option<lock::Held>,
    instance: Option<Instance>,
}

impl Global for Running {}

pub fn is_quitting(cx: &App) -> bool {
    cx.global::<Running>().quitting
}

pub fn quit(cx: &mut App) {
    cx.default_global::<Running>().quitting = true;
    cx.quit();
}

/// Says what went wrong, and quits when the user has read it.
pub fn fail(message: String, cx: &mut App) {
    tracing::error!("[desktop] {message}");
    tell(message, message::OK, cx).detach();
}

/// A message with one button, which quits.
fn tell(message: String, button: &'static str, cx: &mut App) -> gpui::Task<Option<NoticeWindow>> {
    let notice = Notice {
        message: message.into(),
        button,
        on_close: quit,
    };
    open_notice(notice, NOTICE_SIZE, cx)
}

type NoticeWindow = WindowHandle<crate::components::notice::NoticeView>;

fn fail_to_start(error: &WorldError, cx: &mut App) {
    fail(format!("{}\n\n{error}", message::STARTUP_FAILED), cx);
}

/// Starts the app in what `world` found. Whatever goes wrong is shown in a window.
pub fn start(world: Result<Launch, WorldError>, cx: &mut App) {
    cx.set_global(Running::default());
    cx.on_app_quit(|cx| {
        shut_down(cx);
        std::future::ready(())
    })
    .detach();
    cx.on_window_closed(|cx, _| {
        if cx.windows().is_empty() {
            quit(cx);
        }
    })
    .detach();
    let outside = listen(cx);
    let launch = match world {
        Ok(launch) => launch,
        Err(error) => return fail_to_start(&error, cx),
    };
    cx.spawn(async move |cx| {
        if let Err(error) = open(launch, outside, cx).await {
            cx.update(|cx| fail_to_start(&error.into(), cx));
        }
    })
    .detach();
}

/// Stops the server and waits until it has let go of its connections and the database.
fn shut_down(cx: &mut App) {
    let running = std::mem::take(cx.default_global::<Running>());
    if let Some(server) = running.server {
        server.stop();
        tracing::info!("[desktop] stopped");
    }
}

fn tells(outside: &UnboundedSender<Outside>, event: Outside) -> impl Fn() + Send + 'static {
    let outside = outside.clone();
    move || {
        // Fails only when the app has ended already.
        let _ = outside.unbounded_send(event);
    }
}

async fn open(
    launch: Launch,
    outside: UnboundedSender<Outside>,
    cx: &mut AsyncApp,
) -> Result<(), StartError> {
    let Launch {
        settings,
        electron,
        upstreams,
        updates,
    } = launch;
    let background = cx.background_executor().clone();
    let claimed = {
        let data_dir = settings.data_dir.clone();
        let started_again = tells(&outside, Outside::StartedAgain);
        background.spawn(async move { claim(&data_dir, started_again) })
    };
    match claimed.await {
        Ok(Claim::Ours(instance)) => {
            cx.update_global(|running: &mut Running, _| running.instance = Some(instance));
        }
        Ok(Claim::Theirs) => {
            tracing::info!("[desktop] the app is open already");
            cx.update(quit);
            return Ok(());
        }
        // The server says it better when the folder is of no use at all.
        Err(error) => tracing::warn!(%error, "[desktop] cannot tell whether the app is open"),
    }
    let notice = match &electron {
        Some(user_data) => wait_for_electron(user_data, &outside, cx).await,
        None => None,
    };
    if cx.update(|cx| is_quitting(cx)) {
        return Ok(());
    }
    let window = window::open(cx).await;
    if let Some(notice) = notice {
        // Gone already when the user was faster.
        let _ = notice.update(cx, |_, window, _| window.remove_window());
    }
    let starting = background.spawn(async move {
        if let Some(user_data) = electron {
            StoredSettings::open(settings_file(&settings.data_dir)).bring_over(&user_data);
        }
        RunningServer::start(settings, upstreams, tells(&outside, Outside::ServerGaveUp))
    });
    let server = starting.await?;
    cx.update(|cx| {
        if is_quitting(cx) {
            server.stop();
            return;
        }
        set_host(NativeHost::shared(&server), cx);
        let updates = updates(server.handle());
        cx.global_mut::<Running>().server = Some(server);
        if let Some(window) = window {
            window::show_app(window, cx);
            on_serving(updates, window, cx);
        }
    });
    Ok(())
}

/// Waits until the Electron app does not run, and keeps it from starting. Two of them on one
/// folder would throw each other out of Steam, which lets an account play CS2 in one place only,
/// and move the same items twice. Returns the window that asks the user to quit it, if one was
/// needed.
async fn wait_for_electron(
    user_data: &Path,
    outside: &UnboundedSender<Outside>,
    cx: &mut AsyncApp,
) -> Option<NoticeWindow> {
    let background = cx.background_executor().clone();
    let mut notice = None;
    let mut polls = 0;
    while !cx.update(|cx| is_quitting(cx)) {
        let user_data = user_data.to_owned();
        let started_again = tells(outside, Outside::StartedAgain);
        let held = background.spawn(async move { lock::hold(&user_data, started_again) });
        match held.await {
            Ok(Some(held)) => {
                cx.update_global(|running: &mut Running, _| running.electron = Some(held));
                break;
            }
            Ok(None) => {}
            Err(error) => {
                tracing::warn!(%error, "[desktop] cannot tell whether the old app runs");
                break;
            }
        }
        polls += 1;
        if polls == OLD_APP_QUIET_POLLS {
            tracing::warn!("[desktop] waiting for the old app to quit");
            let telling =
                cx.update(|cx| tell(message::OLD_APP_RUNS.to_owned(), message::CANCEL, cx));
            notice = telling.await;
        }
        background.timer(OLD_APP_POLL).await;
    }
    notice
}

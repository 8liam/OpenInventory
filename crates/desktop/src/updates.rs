//! Checks GitHub Releases for a newer version and installs it, or points to the download.

use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::config::{message, updates as config};
use crate::dialogs::{Question, ask};
use crate::navigation::open_externally;
use crate::{Desktop, lock};

/// Set by the runtime of the AppImage the app was started from.
const APP_IMAGE: &str = "APPIMAGE";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    /// Not a release build, or one this app cannot replace.
    Off,
    /// macOS only installs an update of an app signed with a paid Apple account.
    Notify,
    Install,
}

/// `public_key` is empty in every build but a release, which gets it from the release workflow.
fn mode(public_key: &str, os: &str, is_app_image: bool) -> Mode {
    match os {
        _ if public_key.is_empty() => Mode::Off,
        "macos" => Mode::Notify,
        "windows" => Mode::Install,
        "linux" if is_app_image => Mode::Install,
        _ => Mode::Off,
    }
}

/// A verified update that is installed when the app quits.
pub struct Downloaded {
    update: Update,
    installer: Vec<u8>,
    restart: bool,
}

/// Checks now and every few hours, for as long as the app runs.
pub fn start(app: &AppHandle) {
    let updater = app.config().plugins.0.get("updater");
    let public_key = updater
        .and_then(|config| config.get("pubkey")?.as_str())
        .unwrap_or_default();
    let mode = mode(
        public_key,
        std::env::consts::OS,
        std::env::var_os(APP_IMAGE).is_some(),
    );
    if mode == Mode::Off {
        tracing::info!("[updater] off in this build");
        return;
    }
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut checks = tokio::time::interval(config::CHECK_INTERVAL);
        loop {
            checks.tick().await;
            if let Err(error) = check(&app, mode).await {
                tracing::warn!(%error, "[updater] check failed");
            }
        }
    });
}

async fn check(app: &AppHandle, mode: Mode) -> tauri_plugin_updater::Result<()> {
    let Some(update) = app.updater()?.check().await? else {
        return Ok(());
    };
    match mode {
        Mode::Off => {}
        Mode::Notify => notify(app, &update.version).await,
        Mode::Install => download(app, update).await?,
    }
    Ok(())
}

async fn notify(app: &AppHandle, version: &str) {
    let question = Question {
        title: message::UPDATE_AVAILABLE,
        message: format!("OpenInventory {version} is available."),
        detail: message::UPDATE_AVAILABLE_DETAIL,
        accept: message::DOWNLOAD,
        decline: message::DISMISS,
    };
    if ask(app, question).await {
        open_externally(config::RELEASES_URL);
    }
}

async fn download(app: &AppHandle, update: Update) -> tauri_plugin_updater::Result<()> {
    let desktop = app.state::<Desktop>();
    let version = update.version.clone();
    let is_here = |downloaded: &Option<Downloaded>| {
        let downloaded = downloaded.as_ref();
        downloaded.is_some_and(|downloaded| downloaded.update.version == version)
    };
    let is_downloaded = is_here(&lock(&desktop.downloaded));
    if !is_downloaded {
        let installer = update.download(|_, _| {}, || {}).await?;
        *lock(&desktop.downloaded) = Some(Downloaded {
            update,
            installer,
            restart: false,
        });
    }
    let question = Question {
        title: message::UPDATE_READY,
        message: format!("OpenInventory {version} has been downloaded."),
        detail: message::UPDATE_READY_DETAIL,
        accept: message::RESTART,
        decline: message::LATER,
    };
    if ask(app, question).await {
        if let Some(downloaded) = &mut *lock(&desktop.downloaded) {
            downloaded.restart = true;
        }
        app.exit(0);
    }
    Ok(())
}

/// Installs what was downloaded, as the last thing the app does. On Windows this ends the process.
pub fn install(app: &AppHandle) {
    let Some(downloaded) = lock(&app.state::<Desktop>().downloaded).take() else {
        return;
    };
    let restart = downloaded.restart;
    let update = downloaded.update.restart_after_install(restart);
    if let Err(error) = update.install(downloaded.installer) {
        tracing::warn!(%error, "[updater] could not install the update");
    }
    if restart {
        // Lets go of the single-instance lock, which would turn the new one away.
        app.cleanup_before_exit();
        tauri::process::restart(&app.env());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_release_build_updates_and_only_where_it_can_replace_itself() {
        assert_eq!(mode("key", "windows", false), Mode::Install);
        assert_eq!(mode("key", "linux", true), Mode::Install);
        assert_eq!(mode("key", "linux", false), Mode::Off);
        assert_eq!(mode("key", "macos", false), Mode::Notify);
        for os in ["windows", "linux", "macos"] {
            assert_eq!(mode("", os, true), Mode::Off, "{os}");
        }
    }
}

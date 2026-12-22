//! Files the page saves, such as exports. They go to the downloads folder, under a name that is
//! still free: a save dialog cannot be opened from where the webview asks.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

use tauri::webview::DownloadEvent;
use tauri::{AppHandle, Url};
use tauri_plugin_dialog::MessageDialogKind;

use crate::config::message;
use crate::dialogs::tell;
use crate::lock;
use crate::navigation::is_app_url;

/// Where each download under way goes. macOS does not say when one is done.
#[derive(Default)]
pub struct Downloads(Mutex<HashMap<Url, PathBuf>>);

impl Downloads {
    /// Whether the download may go ahead.
    pub fn handle(&self, app: &AppHandle, app_url: &Url, event: DownloadEvent<'_>) -> bool {
        match event {
            DownloadEvent::Requested { url, destination } => {
                let allowed = is_app_url(&url, app_url);
                if allowed {
                    lock(&self.0).insert(url, destination.clone());
                }
                allowed
            }
            DownloadEvent::Finished { url, path, success } => {
                let path = lock(&self.0).remove(&url).or(path);
                match path.filter(|_| success) {
                    // WebView2 shows its own list of downloads.
                    Some(_) if cfg!(windows) => {}
                    Some(path) => {
                        let saved = format!("Saved to {}", path.display());
                        tell(app, saved, MessageDialogKind::Info);
                    }
                    None => tell(app, message::DOWNLOAD_FAILED, MessageDialogKind::Error),
                }
                true
            }
            _ => false,
        }
    }
}

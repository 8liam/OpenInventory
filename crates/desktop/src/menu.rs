//! The macOS menu bar. Windows and Linux show none, as before.

use tauri::menu::{Menu, MenuEvent, MenuItem};
use tauri::{AppHandle, Manager, Wry};

use crate::config::window::LABEL;

const VIEW_MENU: &str = "View";
const RELOAD_ID: &str = "reload";
const RELOAD_LABEL: &str = "Reload";
const RELOAD_KEYS: &str = "CmdOrCtrl+R";

/// The system's usual menus, with the reload command Electron's had.
pub fn build(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let menu = Menu::default(app)?;
    for item in menu.items()? {
        if let Some(submenu) = item.as_submenu()
            && submenu.text()? == VIEW_MENU
        {
            let reload = MenuItem::with_id(app, RELOAD_ID, RELOAD_LABEL, true, Some(RELOAD_KEYS))?;
            submenu.prepend(&reload)?;
        }
    }
    Ok(menu)
}

pub fn handle(app: &AppHandle, event: &MenuEvent) {
    if event.id() == RELOAD_ID
        && let Some(window) = app.get_webview_window(LABEL)
        && let Err(error) = window.reload()
    {
        tracing::warn!(%error, "[desktop] could not reload the page");
    }
}

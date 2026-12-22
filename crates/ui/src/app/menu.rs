//! The menu bar of a Mac, and the keys Electron's own menu had on every system. Windows and Linux
//! show no menu, as before.

use gpui::{Action, App, KeyBinding, Menu, MenuItem, OsAction, SystemMenuType, Window, actions};
use gpui_base::input::{Copy, Cut, Paste, Redo, SelectAll, Undo};
use oi_core::copy::brand;

use super::launch::quit;

actions!(
    openinventory,
    [
        Quit,
        Hide,
        HideOthers,
        ShowAll,
        CloseWindow,
        Minimize,
        Zoom,
        ToggleFullScreen,
    ]
);

/// Cmd on a Mac and Ctrl elsewhere. `KeyBinding::new` does not know GPUI's name for it, `secondary`.
macro_rules! with_main_key {
    ($key:literal) => {
        if cfg!(target_os = "macos") {
            concat!("cmd-", $key)
        } else {
            concat!("ctrl-", $key)
        }
    };
}

fn keys() -> Vec<KeyBinding> {
    vec![
        // On Windows, Electron leaves this to Alt+F4.
        #[cfg(not(windows))]
        KeyBinding::new(with_main_key!("q"), Quit, None),
        KeyBinding::new(with_main_key!("w"), CloseWindow, None),
        KeyBinding::new(with_main_key!("m"), Minimize, None),
        #[cfg(target_os = "macos")]
        KeyBinding::new("ctrl-cmd-f", ToggleFullScreen, None),
        #[cfg(not(target_os = "macos"))]
        KeyBinding::new("f11", ToggleFullScreen, None),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-h", Hide, None),
        #[cfg(target_os = "macos")]
        KeyBinding::new("cmd-alt-h", HideOthers, None),
    ]
}

fn menus() -> [Menu; 5] {
    let app = Menu::new(brand::NAME).items([
        MenuItem::os_submenu("Services", SystemMenuType::Services),
        MenuItem::separator(),
        MenuItem::action(format!("Hide {}", brand::NAME), Hide),
        MenuItem::action("Hide Others", HideOthers),
        MenuItem::action("Show All", ShowAll),
        MenuItem::separator(),
        MenuItem::action(format!("Quit {}", brand::NAME), Quit),
    ]);
    let file = Menu::new("File").items([MenuItem::action("Close Window", CloseWindow)]);
    let edit = Menu::new("Edit").items([
        MenuItem::os_action("Undo", Undo, OsAction::Undo),
        MenuItem::os_action("Redo", Redo, OsAction::Redo),
        MenuItem::separator(),
        MenuItem::os_action("Cut", Cut, OsAction::Cut),
        MenuItem::os_action("Copy", Copy, OsAction::Copy),
        MenuItem::os_action("Paste", Paste, OsAction::Paste),
        MenuItem::os_action("Select All", SelectAll, OsAction::SelectAll),
    ]);
    let view = Menu::new("View").items([MenuItem::action("Toggle Full Screen", ToggleFullScreen)]);
    // The system adds the open windows to the menu with this name.
    let window = Menu::new("Window").items([
        MenuItem::action("Minimize", Minimize),
        MenuItem::action("Zoom", Zoom),
    ]);
    [app, file, edit, view, window]
}

/// Has `act` done to the window in front.
fn in_window<A: Action>(act: fn(&mut Window), cx: &mut App) {
    cx.on_action(move |_: &A, cx| {
        // The window that got the key is busy until this is over.
        cx.defer(move |cx| {
            let Some(window) = cx.active_window() else {
                return;
            };
            if window.update(cx, |_, window, _| act(window)).is_err() {
                tracing::debug!("the window is gone already");
            }
        });
    });
}

pub fn install(cx: &mut App) {
    cx.bind_keys(keys());
    cx.on_action(|_: &Quit, cx| quit(cx));
    cx.on_action(|_: &Hide, cx| cx.hide());
    cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
    cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
    in_window::<CloseWindow>(Window::remove_window, cx);
    in_window::<Minimize>(|window| window.minimize_window(), cx);
    in_window::<Zoom>(|window| window.zoom_window(), cx);
    in_window::<ToggleFullScreen>(|window| window.toggle_fullscreen(), cx);
    // After the keys, which the menus show.
    if cfg!(target_os = "macos") {
        cx.set_menus(menus());
    }
}

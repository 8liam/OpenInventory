//! What the last Electron version leaves behind for this one.
//!
//! The database and the Steam sessions need nothing: they stay where they were. The page's
//! settings do ([`storage`]), and so does the way Electron's updater starts what it installed on
//! Linux.

pub mod storage;

use std::time::Duration;

/// Set for a run that only has to put itself in place. Its AppImages handled that in their start
/// script; the process waits for this one to end.
const INSTALL_ONLY: &str = "APPIMAGE_EXIT_AFTER_INSTALL";
/// Set on every start by the updater. The old app may not have quit yet.
const STARTED_BY_UPDATER: &str = "APPIMAGE_SILENT_INSTALL";
const SET: &str = "true";

/// Long enough for the old app to quit and let go of the port.
const OLD_APP_QUITS_WITHIN: Duration = Duration::from_secs(10);

fn is_set(variable: &impl Fn(&str) -> Option<String>, name: &str) -> bool {
    variable(name).as_deref() == Some(SET)
}

/// Whether the Electron app only installed this version while quitting. The user closed the app,
/// so nothing may open.
pub fn is_install_only(variable: impl Fn(&str) -> Option<String>) -> bool {
    is_set(&variable, INSTALL_ONLY)
}

/// How long to wait for the saved port. Taking another one would hide the settings kept under it.
pub fn port_patience(variable: impl Fn(&str) -> Option<String>) -> Duration {
    if is_set(&variable, STARTED_BY_UPDATER) {
        OLD_APP_QUITS_WITHIN
    } else {
        Duration::ZERO
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The variables `AppImageUpdater.doInstall` of electron-updater 6.8.11 sets.
    #[test]
    fn an_update_installed_on_quit_opens_nothing() {
        let on_quit = |name: &str| {
            let set = ["APPIMAGE_SILENT_INSTALL", "APPIMAGE_EXIT_AFTER_INSTALL"];
            set.contains(&name).then(|| "true".to_owned())
        };
        let on_restart = |name: &str| on_quit(name).filter(|_| name == "APPIMAGE_SILENT_INSTALL");
        assert!(is_install_only(on_quit));
        assert!(!is_install_only(on_restart));
        assert!(!is_install_only(|_| None));
        assert!(port_patience(on_restart) > Duration::from_secs(1));
        assert_eq!(port_patience(|_| None), Duration::ZERO);
    }
}

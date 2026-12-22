//! What the Electron version of this app left behind on the computer.
//!
//! The database and the Steam sessions are used where they are. The choices the React app kept in
//! the browser are copied once ([`storage`]). While that version still runs, this one waits
//! ([`lock`]).

#[cfg_attr(unix, path = "lock_unix.rs")]
#[cfg_attr(windows, path = "lock_windows.rs")]
pub mod lock;
pub mod storage;

use std::path::{Path, PathBuf};

/// Electron's `userData`: the name in `package.json`, in the folder where each system has the
/// settings of its apps.
const USER_DATA: &str = "openinventory";
/// Where `electron/server-process.ts` puts the server's data in it.
const DATA: &str = "data";

const APP_DATA: &str = "APPDATA";
const XDG_CONFIG_HOME: &str = "XDG_CONFIG_HOME";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum System {
    Mac,
    Windows,
    Linux,
}

const THIS_SYSTEM: System = if cfg!(target_os = "macos") {
    System::Mac
} else if cfg!(windows) {
    System::Windows
} else {
    System::Linux
};

/// What Electron calls `appData`.
fn app_data(
    system: System,
    variable: impl Fn(&str) -> Option<PathBuf>,
    home: Option<&Path>,
) -> Option<PathBuf> {
    let filled = |name| variable(name).filter(|value| !value.as_os_str().is_empty());
    let in_home = |folders: &[&str]| {
        let mut path = home?.to_owned();
        path.extend(folders);
        Some(path)
    };
    match system {
        System::Mac => in_home(&["Library", "Application Support"]),
        System::Windows => filled(APP_DATA).or_else(|| in_home(&["AppData", "Roaming"])),
        System::Linux => filled(XDG_CONFIG_HOME).or_else(|| in_home(&[".config"])),
    }
}

/// The folder of the Electron app. `None` when the system does not say where the user's home is.
pub fn user_data() -> Option<PathBuf> {
    let variable = |name: &str| std::env::var_os(name).map(PathBuf::from);
    let folder = app_data(THIS_SYSTEM, variable, std::env::home_dir().as_deref())?;
    Some(folder.join(USER_DATA))
}

/// The server's data in the Electron app's folder.
pub fn data_dir(user_data: &Path) -> PathBuf {
    user_data.join(DATA)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found(system: System, variables: &[(&str, &str)]) -> Option<PathBuf> {
        let variable = |name: &str| {
            let set = variables.iter().find(|(known, _)| *known == name);
            set.map(|(_, value)| PathBuf::from(value))
        };
        app_data(system, variable, Some(Path::new("home")))
    }

    fn path(parts: &[&str]) -> Option<PathBuf> {
        Some(parts.iter().collect())
    }

    #[test]
    fn each_system_has_the_settings_of_its_apps_somewhere_else() {
        let mac = path(&["home", "Library", "Application Support"]);
        assert_eq!(found(System::Mac, &[]), mac);
        assert_eq!(found(System::Mac, &[("XDG_CONFIG_HOME", "x")]), mac);
        let roaming = path(&["home", "AppData", "Roaming"]);
        assert_eq!(found(System::Windows, &[]), roaming);
        assert_eq!(found(System::Windows, &[("APPDATA", "a")]), path(&["a"]));
        let config = path(&["home", ".config"]);
        assert_eq!(found(System::Linux, &[]), config);
        assert_eq!(found(System::Linux, &[("XDG_CONFIG_HOME", "")]), config);
        let moved = found(System::Linux, &[("XDG_CONFIG_HOME", "x")]);
        assert_eq!(moved, path(&["x"]));
    }

    #[test]
    fn without_a_home_there_is_no_folder() {
        assert_eq!(app_data(System::Mac, |_| None, None), None);
    }
}

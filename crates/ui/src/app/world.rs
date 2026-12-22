//! Which data the app opens and whom it talks to.

use super::launch::Launch;
use crate::electron;
use crate::platform::StartError;
use crate::updates::github::GitHub;
use oi_server::Upstreams;
use oi_server::config::{ServerSettings, SettingsError, env};
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Debug, thiserror::Error)]
pub enum WorldError {
    #[error("usage: openinventory-app")]
    Usage,
    #[error(transparent)]
    Start(#[from] StartError),
    #[cfg(feature = "fixture")]
    #[error(transparent)]
    Fixture(#[from] super::fixture::FixtureRunError),
}

/// The settings the Electron app gave its server. The environment can move the data folder, which
/// it could not there, and has no say in the address.
fn settings(
    electron: Option<PathBuf>,
    variable: impl Fn(&str) -> Option<String>,
) -> Result<(ServerSettings, Option<PathBuf>), SettingsError> {
    let own = electron.as_deref().map(electron::data_dir);
    let chosen = variable(env::DATA_DIR).filter(|folder| !folder.is_empty());
    let chosen = chosen.map(PathBuf::from);
    let data_dir = chosen
        .or_else(|| own.clone())
        .ok_or(SettingsError::NoHome)?;
    let from_environment = ServerSettings::read(|name| match name {
        env::PORT => None,
        // Any value: it is replaced below.
        env::DATA_DIR => Some(String::new()),
        name => variable(name),
    })?;
    // Another folder has nothing to do with the Electron app, which may run beside it.
    let electron = electron.filter(|_| own.as_ref() == Some(&data_dir));
    let settings = ServerSettings {
        data_dir,
        ..from_environment
    };
    Ok((settings, electron))
}

/// The accounts in the user's data folder, or made-up ones for the tools that ask for them.
pub fn from_environment() -> Result<Launch, WorldError> {
    let variable = |name: &str| Some(std::env::var_os(name)?.to_string_lossy().into_owned());
    let read = settings(electron::user_data(), variable);
    let (settings, electron) = read.map_err(StartError::from)?;
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(feature = "fixture")]
    if let Some(upstreams) = super::fixture::upstreams_for(&arguments, &settings)? {
        return Ok(Launch {
            settings,
            electron: None,
            upstreams,
            updates: Box::new(|_| None),
        });
    }
    if !arguments.is_empty() {
        return Err(WorldError::Usage);
    }
    Ok(Launch {
        settings,
        electron,
        upstreams: Upstreams::real().map_err(StartError::from)?,
        updates: Box::new(|server| Some(Rc::new(GitHub::for_this_package(server)?))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(variables: &[(&str, &str)]) -> (ServerSettings, Option<PathBuf>) {
        let variable = |name: &str| {
            let set = variables.iter().find(|(known, _)| *known == name);
            set.map(|(_, value)| (*value).to_owned())
        };
        settings(Some(PathBuf::from("electron")), variable).unwrap()
    }

    #[test]
    fn the_electron_apps_data_is_used_where_it_is() {
        let folder = PathBuf::from("electron");
        for variables in [&[][..], &[("OPENINVENTORY_DATA_DIR", "")]] {
            let (settings, electron) = read(variables);
            assert_eq!(settings.data_dir, folder.join("data"));
            assert_eq!(electron.as_ref(), Some(&folder));
        }
    }

    #[test]
    fn the_environment_can_move_the_data_away_from_the_electron_app() {
        let (settings, electron) = read(&[("OPENINVENTORY_DATA_DIR", "elsewhere")]);
        assert_eq!(settings.data_dir, PathBuf::from("elsewhere"));
        assert_eq!(electron, None);
        // The same folder by another way is still the Electron app's.
        let same = PathBuf::from("electron").join("data");
        let (_, electron) = read(&[("OPENINVENTORY_DATA_DIR", same.to_str().unwrap())]);
        assert_eq!(electron, Some(PathBuf::from("electron")));
    }

    #[test]
    fn a_port_for_the_web_server_cannot_stop_the_app() {
        read(&[("OPENINVENTORY_PORT", "not a port")]);
    }

    #[test]
    fn without_a_home_the_folder_has_to_be_named() {
        assert_eq!(settings(None, |_| None), Err(SettingsError::NoHome));
        let named = |name: &str| (name == env::DATA_DIR).then(|| "named".to_owned());
        assert!(settings(None, named).is_ok());
    }
}

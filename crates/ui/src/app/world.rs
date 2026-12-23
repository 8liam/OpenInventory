//! Which data the app opens and whom it talks to.

use super::config::DATA_DIR;
use super::launch::Launch;
use crate::electron;
use crate::platform::StartError;
use crate::updates::github::GitHub;
use oi_server::Upstreams;
use std::path::PathBuf;
use std::rc::Rc;

#[derive(Debug, thiserror::Error)]
pub enum WorldError {
    #[error("usage: openinventory-app")]
    Usage,
    #[error("No home folder found. Set {DATA_DIR}.")]
    NoHome,
    #[error(transparent)]
    Start(#[from] StartError),
    #[cfg(feature = "fixture")]
    #[error(transparent)]
    Fixture(#[from] super::fixture::FixtureRunError),
}

/// The data folder, and the Electron app's own folder when the data is in there. The environment can
/// move the data, which it could not in the Electron app.
fn folders(
    electron: Option<PathBuf>,
    variable: impl Fn(&str) -> Option<String>,
) -> Result<(PathBuf, Option<PathBuf>), WorldError> {
    let own = electron.as_deref().map(electron::data_dir);
    let chosen = variable(DATA_DIR).filter(|folder| !folder.is_empty());
    let chosen = chosen.map(PathBuf::from);
    let data_dir = chosen.or_else(|| own.clone()).ok_or(WorldError::NoHome)?;
    // Another folder has nothing to do with the Electron app, which may run beside it.
    let electron = electron.filter(|_| own.as_ref() == Some(&data_dir));
    Ok((data_dir, electron))
}

/// The accounts in the user's data folder, or made-up ones for the tools that ask for them.
pub fn from_environment() -> Result<Launch, WorldError> {
    let variable = |name: &str| Some(std::env::var_os(name)?.to_string_lossy().into_owned());
    let (data_dir, electron) = folders(electron::user_data(), variable)?;
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(feature = "fixture")]
    if let Some(upstreams) = super::fixture::upstreams_for(&arguments, &data_dir)? {
        return Ok(Launch {
            data_dir,
            electron: None,
            upstreams,
            updates: Box::new(|_| None),
        });
    }
    if !arguments.is_empty() {
        return Err(WorldError::Usage);
    }
    Ok(Launch {
        data_dir,
        electron,
        upstreams: Upstreams::real().map_err(StartError::from)?,
        updates: Box::new(|server| Some(Rc::new(GitHub::for_this_package(server)?))),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(variables: &[(&str, &str)]) -> (PathBuf, Option<PathBuf>) {
        let variable = |name: &str| {
            let set = variables.iter().find(|(known, _)| *known == name);
            set.map(|(_, value)| (*value).to_owned())
        };
        folders(Some(PathBuf::from("electron")), variable).unwrap()
    }

    #[test]
    fn the_electron_apps_data_is_used_where_it_is() {
        let folder = PathBuf::from("electron");
        for variables in [&[][..], &[("OPENINVENTORY_DATA_DIR", "")]] {
            let (data_dir, electron) = read(variables);
            assert_eq!(data_dir, folder.join("data"));
            assert_eq!(electron.as_ref(), Some(&folder));
        }
    }

    #[test]
    fn the_environment_can_move_the_data_away_from_the_electron_app() {
        let (data_dir, electron) = read(&[("OPENINVENTORY_DATA_DIR", "elsewhere")]);
        assert_eq!(data_dir, PathBuf::from("elsewhere"));
        assert_eq!(electron, None);
        // The same folder by another way is still the Electron app's.
        let same = PathBuf::from("electron").join("data");
        let (_, electron) = read(&[("OPENINVENTORY_DATA_DIR", same.to_str().unwrap())]);
        assert_eq!(electron, Some(PathBuf::from("electron")));
    }

    #[test]
    fn without_a_home_the_folder_has_to_be_named() {
        assert!(matches!(folders(None, |_| None), Err(WorldError::NoHome)));
        let named = |name: &str| (name == DATA_DIR).then(|| "named".to_owned());
        assert!(folders(None, named).is_ok());
    }
}

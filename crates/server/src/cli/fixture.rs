//! `openinventory --fixture <dir> [--scenario <name>]`: the server on made-up accounts.

use std::path::PathBuf;

use oi_server::Upstreams;
use oi_server::config::{ServerSettings, env as settings_env};
use oi_server::fixture::{CLOCK_MS, FixtureDataError, upstreams, write_data_dir};
use oi_steam::gateway::fixture::FixtureError;

const FIXTURE_FLAG: &str = "--fixture";
const SCENARIO_FLAG: &str = "--scenario";
const DEFAULT_SCENARIO: &str = "main";

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct FixtureOptions {
    pub directory: PathBuf,
    pub scenario: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum FixtureRunError {
    /// The default is where the real accounts live.
    #[error(
        "a fixture run needs its own data directory: set {}",
        settings_env::DATA_DIR
    )]
    NoDataDir,
    #[error(transparent)]
    Steam(#[from] FixtureError),
    #[error("the data directory could not be filled: {0}")]
    Data(#[from] FixtureDataError),
}

pub(super) fn parse(arguments: &[String]) -> Option<FixtureOptions> {
    let (directory, scenario) = match arguments {
        [flag, directory] if flag == FIXTURE_FLAG => (directory, None),
        [flag, directory, other, scenario] if flag == FIXTURE_FLAG && other == SCENARIO_FLAG => {
            (directory, Some(scenario.clone()))
        }
        _ => return None,
    };
    Some(FixtureOptions {
        directory: directory.into(),
        scenario,
    })
}

/// The scenario's outside world, and its data directory filled if it is empty.
pub(crate) fn prepare(
    options: &FixtureOptions,
    settings: &ServerSettings,
) -> Result<Upstreams, FixtureRunError> {
    if std::env::var_os(settings_env::DATA_DIR).is_none() {
        return Err(FixtureRunError::NoDataDir);
    }
    let scenario = options.scenario.as_deref().unwrap_or(DEFAULT_SCENARIO);
    let is_empty = settings
        .data_dir
        .read_dir()
        .map_or(true, |mut entries| entries.next().is_none());
    if is_empty {
        write_data_dir(&options.directory, scenario, &settings.data_dir, "")?;
    }
    Ok(upstreams(&options.directory, scenario, CLOCK_MS)?)
}

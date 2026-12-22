//! `openinventory --fixture <dir> [--scenario <name>]`, for the parity tools.
//!
//! Those tools start one command for many scenarios and say the rest in variables, so the folder,
//! the scenario and the time can also come from there (see `docs/rust/architecture.md`).

use std::path::PathBuf;

use oi_server::Upstreams;
use oi_server::config::{ServerSettings, env as settings_env};
use oi_server::fixture::{CLOCK_MS, FixtureDataError, upstreams, write_data_dir};
use oi_steam::gateway::fixture::FixtureError;

const FIXTURE_FLAG: &str = "--fixture";
const SCENARIO_FLAG: &str = "--scenario";
const DIRECTORY_VARIABLE: &str = "PARITY_FIXTURE_DIR";
const SCENARIO_VARIABLE: &str = "PARITY_SCENARIO";
const CLOCK_VARIABLE: &str = "PARITY_CLOCK_MS";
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
    #[error("{CLOCK_VARIABLE} must be a time in milliseconds")]
    Clock,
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

/// The run the parity tools' variables ask for, if they are set.
pub(super) fn from_env() -> Option<FixtureOptions> {
    Some(FixtureOptions {
        directory: std::env::var_os(DIRECTORY_VARIABLE)?.into(),
        scenario: None,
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
    let from_environment = || std::env::var(SCENARIO_VARIABLE).ok();
    let scenario = options.scenario.clone().or_else(from_environment);
    let scenario = scenario.as_deref().unwrap_or(DEFAULT_SCENARIO);
    let clock_ms = match std::env::var(CLOCK_VARIABLE) {
        Ok(text) => text.parse().map_err(|_| FixtureRunError::Clock)?,
        Err(_) => CLOCK_MS,
    };
    let is_empty = settings
        .data_dir
        .read_dir()
        .map_or(true, |mut entries| entries.next().is_none());
    if is_empty {
        write_data_dir(&options.directory, scenario, &settings.data_dir, "")?;
    }
    Ok(upstreams(&options.directory, scenario, clock_ms)?)
}

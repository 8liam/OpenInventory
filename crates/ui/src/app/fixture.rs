use super::config::DATA_DIR;
use oi_server::Upstreams;
use oi_server::fixture::{CLOCK_MS, FixtureDataError, FixtureError, upstreams, write_data_dir};
use std::path::Path;

const FIXTURE_FLAG: &str = "--fixture";
const SCENARIO_FLAG: &str = "--scenario";
const DEFAULT_SCENARIO: &str = "main";

#[derive(Debug, thiserror::Error)]
pub enum FixtureRunError {
    /// The default is where the real accounts live.
    #[error("a fixture run needs its own data directory: set {DATA_DIR}")]
    NoDataDir,
    #[error(transparent)]
    Steam(#[from] FixtureError),
    #[error("the data directory could not be filled: {0}")]
    Data(#[from] FixtureDataError),
}

/// `--fixture <dir> [--scenario <name>]`. `None` for any other arguments.
pub fn upstreams_for(
    arguments: &[String],
    data_dir: &Path,
) -> Result<Option<Upstreams>, FixtureRunError> {
    let (directory, scenario) = match arguments {
        [flag, directory] if flag == FIXTURE_FLAG => (directory, DEFAULT_SCENARIO),
        [flag, directory, other, scenario] if flag == FIXTURE_FLAG && other == SCENARIO_FLAG => {
            (directory, scenario.as_str())
        }
        _ => return Ok(None),
    };
    if std::env::var_os(DATA_DIR).is_none() {
        return Err(FixtureRunError::NoDataDir);
    }
    let directory = Path::new(directory);
    let is_empty = data_dir
        .read_dir()
        .map_or(true, |mut entries| entries.next().is_none());
    if is_empty {
        write_data_dir(directory, scenario, data_dir, "")?;
    }
    Ok(Some(upstreams(directory, scenario, CLOCK_MS)?))
}

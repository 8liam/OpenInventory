//! Runs the server on the parity harness's fixture (`fixtures/parity`) in place of the outside
//! world: made-up Steam accounts, a clock that stands still, and price and item files from disk.

use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::{fs, io};

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use jiff::tz::TimeZone;
use oi_core::storage::config::{item_data, price_data};
use oi_steam::accounts::{CreateGateway, CreateSignIn, SESSIONS_DIR};
pub use oi_steam::gateway::fixture::FixtureError;
use oi_steam::gateway::fixture::FixtureSteam;
use rusqlite::{Connection, params};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::clock::Clock;
use crate::db::DB_FILE;
use crate::http::{Fetch, FetchError, FetchRequest, FetchResponse};
use crate::upstreams::{GatewayParts, SteamSource, Upstreams};

/// The instant everything in the fixture is recorded at, 2026-11-18T09:30:00Z.
pub const CLOCK_MS: i64 = 1_794_994_200_000;

const CATALOG_DIR: &str = "catalog";
const FEEDS_DIR: &str = "feeds";
const PRICE_BOOKS_DIR: &str = "price-books";
const SCHEMA_FILE: &str = "schema.sql";
const SEED_FILE: &str = "seed.sql";
const SCENARIOS_FILE: &str = "scenarios.json";
const GATEWAY_FILE: &str = "gateway.json";
const OK: u16 = 200;

#[derive(Debug, thiserror::Error)]
pub enum FixtureDataError {
    #[error("{}: {source}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error(transparent)]
    Io(#[from] io::Error),
    #[error(transparent)]
    Sqlite(#[from] rusqlite::Error),
    #[error(transparent)]
    Json(#[from] serde_json::Error),
    #[error("there is no scenario {0}")]
    NoScenario(String),
    #[error("there is no saved login for {0}")]
    NoAccount(String),
}

struct FrozenClock(i64);

impl Clock for FrozenClock {
    fn now_ms(&self) -> i64 {
        self.0
    }
}

/// Answers the price feeds and item files from the fixture. There is no other network.
struct FixtureFiles(PathBuf);

impl FixtureFiles {
    fn folder_of(url: &str) -> Option<&'static str> {
        if url.starts_with(price_data::BASE_URL) {
            Some(FEEDS_DIR)
        } else {
            url.starts_with(item_data::BASE_URL).then_some(CATALOG_DIR)
        }
    }

    fn read(&self, request: FetchRequest) -> Result<FetchResponse, FetchError> {
        let file = request.url.rsplit('/').next().unwrap_or_default();
        let folder = Self::folder_of(&request.url)
            .ok_or_else(|| FetchError::Failed("the fixture has no network".to_owned()))?;
        let body = fs::read(self.0.join(folder).join(file))
            .map_err(|error| FetchError::Failed(error.to_string()))?;
        Ok(FetchResponse {
            status: OK,
            url: request.url,
            body: body.into(),
        })
    }
}

impl Fetch for FixtureFiles {
    fn fetch(&self, request: FetchRequest) -> BoxFuture<'_, Result<FetchResponse, FetchError>> {
        std::future::ready(self.read(request)).boxed()
    }
}

impl SteamSource for FixtureSteam {
    fn create_gateway(&self, parts: GatewayParts) -> CreateGateway {
        self.create_gateway(parts.sessions, parts.now)
    }

    fn create_sign_in(&self) -> CreateSignIn {
        self.create_sign_in()
    }
}

/// The outside world as one scenario of the fixture in `directory` has it.
pub fn upstreams(
    directory: &Path,
    scenario: &str,
    clock_ms: i64,
) -> Result<Upstreams, FixtureError> {
    Ok(Upstreams {
        clock: Arc::new(FrozenClock(clock_ms)),
        http: Arc::new(FixtureFiles(directory.to_owned())),
        zone: TimeZone::UTC,
        steam: Arc::new(FixtureSteam::load(directory, scenario)?),
    })
}

/// The parts of a scenario its data directory depends on.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Scenario {
    accounts: Vec<ScenarioAccount>,
    /// False for a database with no rows of its own.
    #[serde(default = "seeded")]
    seed_rows: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ScenarioAccount {
    steam_id: String,
}

const fn seeded() -> bool {
    true
}

fn text(path: PathBuf) -> Result<String, FixtureDataError> {
    fs::read_to_string(&path).map_err(|source| FixtureDataError::Read { path, source })
}

fn json<T: DeserializeOwned>(path: PathBuf) -> Result<T, FixtureDataError> {
    Ok(serde_json::from_str(&text(path)?)?)
}

/// Stores every JSON file of `folder` in the cache, under a key made from its name.
fn fill_cache(
    db: &Connection,
    folder: &Path,
    key: impl Fn(&str) -> String,
) -> Result<(), FixtureDataError> {
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        let name = path.file_stem().and_then(OsStr::to_str).unwrap_or_default();
        db.execute(
            "INSERT INTO cache (key, value, fetched_at) VALUES (?, ?, ?)",
            params![key(name), text(path.clone())?, CLOCK_MS],
        )?;
    }
    Ok(())
}

/// Fills an empty `data_dir` with the database and saved logins `scenario` starts from, then runs
/// `extra_sql`. The same as `scripts/parity/fixture.ts`.
pub fn write_data_dir(
    directory: &Path,
    scenario: &str,
    data_dir: &Path,
    extra_sql: &str,
) -> Result<(), FixtureDataError> {
    let mut scenarios: HashMap<String, Scenario> = json(directory.join(SCENARIOS_FILE))?;
    let scenario = scenarios
        .remove(scenario)
        .ok_or_else(|| FixtureDataError::NoScenario(scenario.to_owned()))?;
    let gateway: Value = json(directory.join(GATEWAY_FILE))?;
    let sessions = data_dir.join(SESSIONS_DIR);
    fs::create_dir_all(&sessions)?;

    let mut db = Connection::open(data_dir.join(DB_FILE))?;
    db.execute_batch(&text(directory.join(SCHEMA_FILE))?)?;
    if scenario.seed_rows {
        db.execute_batch(&text(directory.join(SEED_FILE))?)?;
    }
    let filling = db.transaction()?;
    fill_cache(&filling, &directory.join(CATALOG_DIR), |name| {
        format!("{}{name}", item_data::CACHE_PREFIX)
    })?;
    fill_cache(&filling, &directory.join(PRICE_BOOKS_DIR), |name| {
        format!("{}{}", price_data::CACHE_PREFIX, name.replacen('-', ":", 1))
    })?;
    filling.commit()?;
    // The seed knows every account, but a scenario may use fewer.
    let ids: Vec<&str> = scenario
        .accounts
        .iter()
        .map(|account| account.steam_id.as_str())
        .collect();
    db.execute(
        "DELETE FROM accounts WHERE steam_id NOT IN (SELECT value FROM json_each(?))",
        [serde_json::to_string(&ids)?],
    )?;
    db.execute_batch(extra_sql)?;
    for id in ids {
        let session = gateway
            .get(id)
            .and_then(|account| account.get("session"))
            .ok_or_else(|| FixtureDataError::NoAccount(id.to_owned()))?;
        fs::write(sessions.join(format!("{id}.json")), session.to_string())?;
    }
    Ok(())
}

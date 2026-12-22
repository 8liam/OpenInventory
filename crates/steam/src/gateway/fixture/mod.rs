//! A stand-in for Steam that plays the parity harness's scenarios (`fixtures/parity`). It
//! follows the same rules as the harness's Node gateway: every change bumps the snapshot
//! revision by exactly one, and nothing changes by itself.

#[cfg(not(debug_assertions))]
compile_error!("the `fixture` feature replaces Steam with made-up accounts; never release it");

mod config;
mod files;
mod gateway;
mod sign_in;
mod state;

use std::collections::HashMap;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde::de::DeserializeOwned;

use super::{NowMs, StorageGateway};
use crate::accounts::{
    AccountsError, CreateGateway, CreateSignIn, SavedSession, SessionFile, SessionStore,
};
use config::{GATEWAY_FILE, SCENARIOS_FILE};
use files::{AccountFixture, Scenario};
use gateway::FixtureGateway;
use sign_in::FixtureSignIn;

#[derive(Debug, thiserror::Error)]
pub enum FixtureError {
    #[error("could not read {}", path.display())]
    Read { path: PathBuf, source: io::Error },
    #[error("{} does not fit", path.display())]
    Parse {
        path: PathBuf,
        source: serde_json::Error,
    },
    #[error("there is no scenario {0}")]
    NoScenario(String),
}

/// One scenario, and everything the accounts in it hold.
#[derive(Clone)]
pub struct FixtureSteam(Arc<World>);

struct World {
    accounts: HashMap<String, AccountFixture>,
    scenario: Scenario,
}

fn read<T: DeserializeOwned>(path: PathBuf) -> Result<T, FixtureError> {
    let text = match std::fs::read(&path) {
        Ok(text) => text,
        Err(source) => return Err(FixtureError::Read { path, source }),
    };
    serde_json::from_slice(&text).map_err(|source| FixtureError::Parse { path, source })
}

impl FixtureSteam {
    /// Reads `gateway.json` and `scenarios.json` in `directory`.
    pub fn load(directory: &Path, scenario: &str) -> Result<Self, FixtureError> {
        let mut scenarios: HashMap<String, Scenario> = read(directory.join(SCENARIOS_FILE))?;
        let scenario = scenarios
            .remove(scenario)
            .ok_or_else(|| FixtureError::NoScenario(scenario.to_owned()))?;
        Ok(Self(Arc::new(World {
            accounts: read(directory.join(GATEWAY_FILE))?,
            scenario,
        })))
    }

    pub fn gateway(
        &self,
        steam_id: &str,
        session_file: SessionFile,
        now: NowMs,
    ) -> Result<Arc<dyn StorageGateway>, AccountsError> {
        let unknown = || AccountsError::NoFixture(steam_id.to_owned());
        let account = self.0.accounts.get(steam_id).ok_or_else(unknown)?;
        let mut setups = self.0.scenario.accounts.iter();
        let setup = setups.find(|setup| setup.steam_id == steam_id);
        Ok(Arc::new(FixtureGateway::new(
            account.clone(),
            setup.cloned().unwrap_or_default(),
            session_file,
            now,
        )))
    }

    /// For [`AccountManagerOptions`](crate::accounts::AccountManagerOptions).
    pub fn create_gateway(&self, sessions: SessionStore, now: NowMs) -> CreateGateway {
        let steam = self.clone();
        Box::new(move |session: SavedSession| {
            let file = sessions.for_account(&session.steam_id)?;
            steam.gateway(&session.steam_id, file, Arc::clone(&now))
        })
    }

    /// For [`AccountManagerOptions`](crate::accounts::AccountManagerOptions).
    pub fn create_sign_in(&self) -> CreateSignIn {
        let steam = self.clone();
        Box::new(move |on_signed_in| Arc::new(FixtureSignIn::new(steam, on_signed_in)))
    }
}

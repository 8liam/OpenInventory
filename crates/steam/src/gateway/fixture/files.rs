//! `gateway.json` and `scenarios.json` of the parity harness.

use std::collections::HashMap;
use std::sync::Arc;

use oi_core::storage::types::{AuthState, TransferState};
use serde::{Deserialize, Deserializer};

use crate::GcItem;
use crate::accounts::SavedSession;

fn shared<'de, D: Deserializer<'de>, T: FromIterator<Arc<GcItem>>>(
    deserializer: D,
) -> Result<T, D::Error> {
    let items = Vec::<GcItem>::deserialize(deserializer)?;
    Ok(items.into_iter().map(Arc::new).collect())
}

/// What one account holds.
#[derive(Clone, Deserialize)]
pub(super) struct AccountFixture {
    pub session: SavedSession,
    #[serde(deserialize_with = "shared")]
    pub inventory: Vec<Arc<GcItem>>,
    pub units: Vec<UnitFixture>,
    /// A Terminal's offers, in the order it makes them.
    pub offers: HashMap<String, Vec<OfferFixture>>,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct UnitFixture {
    pub id: String,
    pub name: String,
    /// What Steam reports, which may be more than `items` lists.
    pub item_count: u32,
    #[serde(deserialize_with = "shared")]
    pub items: Arc<[Arc<GcItem>]>,
}

#[derive(Clone, Deserialize)]
pub(super) struct OfferFixture {
    pub points: u32,
    #[serde(deserialize_with = "shared")]
    pub items: Vec<Arc<GcItem>>,
}

/// One state of the app.
#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Scenario {
    pub accounts: Vec<AccountSetup>,
    pub login: AuthState,
    pub login_start: Option<AuthState>,
    /// The account that approves a sign-in as soon as it starts.
    pub login_adds: Option<String>,
}

/// How a scenario changes one account.
#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct AccountSetup {
    pub steam_id: String,
    /// Connects the first time something asks for it.
    pub lazy: bool,
    /// Owns nothing.
    pub empty: bool,
    pub unloaded_units: Vec<String>,
    pub reconnect_error: Option<String>,
    pub snapshot: SnapshotSetup,
}

impl AccountSetup {
    pub(super) fn is_loaded(&self, unit: &UnitFixture) -> bool {
        !self.unloaded_units.contains(&unit.id)
    }
}

#[derive(Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub(super) struct SnapshotSetup {
    pub auth: Option<AuthState>,
    pub loading_units: bool,
    pub transfer: Option<TransferState>,
    pub sync_error: Option<String>,
}

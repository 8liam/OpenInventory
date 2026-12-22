use std::error::Error;
use std::sync::Arc;

use oi_core::accounts::types::{Account, AccountLabel};
use oi_core::storage::config::LOGIN_COOLDOWN_KEY;

use crate::GcItem;
use crate::blocking::BlockingError;

/// A failure of whatever holds the data. This crate only logs it and passes it on.
#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub struct StoreError(Box<dyn Error + Send + Sync>);

impl StoreError {
    pub fn new(error: impl Into<Box<dyn Error + Send + Sync>>) -> Self {
        Self(error.into())
    }
}

impl From<BlockingError> for StoreError {
    fn from(error: BlockingError) -> Self {
        Self::new(error)
    }
}

/// The stored contents of one storage unit.
#[derive(Debug, Clone, PartialEq)]
pub struct StoredUnit {
    pub unit_id: String,
    /// How many items Steam said the unit held when these were read.
    pub item_count: u32,
    pub items: Vec<Arc<GcItem>>,
}

/// The part of the database that accounts and their gateways use. Calls may block; this crate
/// makes them from Tokio's blocking pool.
pub trait AccountStore: Send + Sync {
    /// A cached value, however old.
    fn cached_stale(&self, key: &str) -> Result<Option<String>, StoreError>;
    fn set_cached(&self, key: &str, value: &str) -> Result<(), StoreError>;

    fn save_unit(
        &self,
        steam_id: &str,
        unit_id: &str,
        item_count: u32,
        items: &[Arc<GcItem>],
    ) -> Result<(), StoreError>;
    fn load_units(&self, steam_id: &str) -> Result<Vec<StoredUnit>, StoreError>;
    /// Forgets the account's units that are not in `keep_ids`.
    fn prune_units(&self, steam_id: &str, keep_ids: &[&str]) -> Result<(), StoreError>;
    fn clear_units(&self, steam_id: &str) -> Result<(), StoreError>;

    /// Tracked accounts, oldest first.
    fn list_accounts(&self) -> Result<Vec<Account>, StoreError>;
    /// Registers an account; does nothing when it is already tracked (its label is kept).
    fn add_account(&self, steam_id: &str) -> Result<(), StoreError>;
    /// Returns false when the account isn't tracked.
    fn set_account_label(
        &self,
        steam_id: &str,
        label: Option<AccountLabel>,
    ) -> Result<bool, StoreError>;
    /// Stops tracking an account. Its history stays and reattaches if it is added again.
    fn remove_account(&self, steam_id: &str) -> Result<(), StoreError>;
}

/// Each account throttles independently, so its cooldown is stored under its own key.
#[must_use]
pub fn login_cooldown_key(steam_id: &str) -> String {
    format!("{LOGIN_COOLDOWN_KEY}:{steam_id}")
}

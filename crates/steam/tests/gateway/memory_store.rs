use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex};

use oi_core::accounts::types::{Account, AccountLabel};
use oi_steam::GcItem;
use oi_steam::accounts::{AccountStore, StoreError, StoredUnit};

type Key = (String, String);

/// The store the server has a database for.
#[derive(Default)]
pub struct MemoryStore {
    pub cache: Mutex<HashMap<String, String>>,
    pub units: Mutex<BTreeMap<Key, StoredUnit>>,
    accounts: Mutex<Vec<Account>>,
    /// Every write of unit contents, as `unit:count`.
    pub saves: Mutex<Vec<String>>,
    /// Makes every call for units fail.
    pub broken: Mutex<bool>,
}

impl MemoryStore {
    fn check(&self) -> Result<(), StoreError> {
        if *self.broken.lock().unwrap() {
            return Err(StoreError::new("the disk is full"));
        }
        Ok(())
    }

    pub fn unit_ids(&self) -> Vec<String> {
        let units = self.units.lock().unwrap();
        units.keys().map(|(_, unit)| unit.clone()).collect()
    }
}

impl AccountStore for MemoryStore {
    fn cached_stale(&self, key: &str) -> Result<Option<String>, StoreError> {
        Ok(self.cache.lock().unwrap().get(key).cloned())
    }

    fn set_cached(&self, key: &str, value: &str) -> Result<(), StoreError> {
        let mut cache = self.cache.lock().unwrap();
        cache.insert(key.into(), value.into());
        Ok(())
    }

    fn save_unit(
        &self,
        steam_id: &str,
        unit_id: &str,
        item_count: u32,
        items: &[Arc<GcItem>],
    ) -> Result<(), StoreError> {
        self.check()?;
        let mut saves = self.saves.lock().unwrap();
        saves.push(format!("{unit_id}:{item_count}"));
        self.units.lock().unwrap().insert(
            (steam_id.into(), unit_id.into()),
            StoredUnit {
                unit_id: unit_id.into(),
                item_count,
                items: items.to_vec(),
            },
        );
        Ok(())
    }

    fn load_units(&self, steam_id: &str) -> Result<Vec<StoredUnit>, StoreError> {
        self.check()?;
        let units = self.units.lock().unwrap();
        let own = units.iter().filter(|((owner, _), _)| owner == steam_id);
        Ok(own.map(|(_, unit)| unit.clone()).collect())
    }

    fn prune_units(&self, steam_id: &str, keep_ids: &[&str]) -> Result<(), StoreError> {
        self.check()?;
        let mut units = self.units.lock().unwrap();
        units.retain(|(owner, unit), _| owner != steam_id || keep_ids.contains(&unit.as_str()));
        Ok(())
    }

    fn clear_units(&self, steam_id: &str) -> Result<(), StoreError> {
        self.check()?;
        let mut units = self.units.lock().unwrap();
        units.retain(|(owner, _), _| owner != steam_id);
        Ok(())
    }

    fn list_accounts(&self) -> Result<Vec<Account>, StoreError> {
        Ok(self.accounts.lock().unwrap().clone())
    }

    fn add_account(&self, steam_id: &str) -> Result<(), StoreError> {
        let mut accounts = self.accounts.lock().unwrap();
        if accounts.iter().all(|account| account.steam_id != steam_id) {
            let added_at = accounts.len() as i64;
            accounts.push(Account {
                steam_id: steam_id.into(),
                label: None,
                added_at,
            });
        }
        Ok(())
    }

    fn set_account_label(
        &self,
        steam_id: &str,
        label: Option<AccountLabel>,
    ) -> Result<bool, StoreError> {
        let mut accounts = self.accounts.lock().unwrap();
        let mut accounts = accounts.iter_mut();
        let account = accounts.find(|account| account.steam_id == steam_id);
        Ok(account.map(|account| account.label = label).is_some())
    }

    fn remove_account(&self, steam_id: &str) -> Result<(), StoreError> {
        let mut accounts = self.accounts.lock().unwrap();
        accounts.retain(|account| account.steam_id != steam_id);
        Ok(())
    }
}

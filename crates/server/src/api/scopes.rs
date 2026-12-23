use std::sync::{Arc, Mutex};

use indexmap::IndexMap;

use super::config::TRACKED_SCOPES_KEY;
use super::query::PriceScope;
use crate::db::{Database, DbError};
use crate::sync::lock;

/// The price scopes the dashboard has been viewed in; the background job records history for
/// each.
///
/// Every call blocks; see [`crate::blocking`].
pub(super) struct TrackedScopes {
    db: Arc<Database>,
    /// Held from reading the list to storing it.
    changing: Mutex<()>,
}

/// The stored scope ids, or `None` (after a warning) when they are corrupt.
fn parse_stored(json: Option<&str>) -> Option<Vec<String>> {
    let Some(json) = json.filter(|json| !json.is_empty()) else {
        return Some(Vec::new());
    };
    serde_json::from_str(json)
        .inspect_err(|error| tracing::warn!(%error, "stored price scopes are corrupt"))
        .ok()
}

impl TrackedScopes {
    pub(super) fn new(db: Arc<Database>) -> Self {
        Self {
            db,
            changing: Mutex::default(),
        }
    }

    /// The default scope, then those that were viewed.
    pub(super) fn list(&self) -> Result<Vec<PriceScope>, DbError> {
        let _guard = lock(&self.changing);
        self.read()
    }

    pub(super) fn remember(&self, scope: &PriceScope) -> Result<(), DbError> {
        let _guard = lock(&self.changing);
        let mut known = self.read()?;
        if known.contains(scope) {
            return Ok(());
        }
        known.push(scope.clone());
        let ids: Vec<String> = known.iter().map(PriceScope::to_string).collect();
        self.db
            .set_cached(TRACKED_SCOPES_KEY, &serde_json::to_string(&ids)?)
    }

    fn read(&self) -> Result<Vec<PriceScope>, DbError> {
        let json = self.db.cached_stale(TRACKED_SCOPES_KEY)?;
        let stored = match parse_stored(json.as_deref()) {
            Some(stored) => stored,
            None => {
                // Reset, so the warning is given once rather than on every call.
                self.db.set_cached(TRACKED_SCOPES_KEY, "[]")?;
                Vec::new()
            }
        };
        let default = PriceScope::default();
        let mut scopes = IndexMap::from([(default.to_string(), default)]);
        for id in stored {
            if let Some(scope) = PriceScope::parse(&id) {
                scopes.insert(id, scope);
            }
        }
        Ok(scopes.into_values().collect())
    }
}

#[cfg(test)]
mod tests {
    use oi_core::settings::config::Marketplace;

    use super::*;
    use crate::test_support::TestDb;

    fn scope(currency: &str, marketplace: Marketplace) -> PriceScope {
        PriceScope {
            currency: currency.to_owned(),
            marketplace,
        }
    }

    fn ids(scopes: &TrackedScopes) -> Vec<String> {
        let scopes = scopes.list().unwrap();
        scopes.iter().map(PriceScope::to_string).collect()
    }

    fn stored(test: &TestDb) -> Option<String> {
        test.db.cached_stale(TRACKED_SCOPES_KEY).unwrap()
    }

    #[test]
    fn a_viewed_scope_is_stored_once_after_the_default() {
        let test = TestDb::new();
        let scopes = TrackedScopes::new(Arc::clone(&test.db));
        assert_eq!(ids(&scopes), ["USD:buff163"]);
        scopes.remember(&PriceScope::default()).unwrap();
        assert_eq!(stored(&test), None);
        for _ in 0..2 {
            scopes.remember(&scope("EUR", Marketplace::Steam)).unwrap();
        }
        assert_eq!(
            stored(&test).as_deref(),
            Some(r#"["USD:buff163","EUR:steam"]"#)
        );
    }

    #[test]
    fn a_corrupt_list_is_reset_and_unknown_marketplaces_are_left_out() {
        let test = TestDb::new();
        let scopes = TrackedScopes::new(Arc::clone(&test.db));
        for corrupt in ["{oops", r#"{"a":1}"#, "[1]"] {
            test.db.set_cached(TRACKED_SCOPES_KEY, corrupt).unwrap();
            assert_eq!(ids(&scopes), ["USD:buff163"], "{corrupt}");
            assert_eq!(stored(&test).as_deref(), Some("[]"), "{corrupt}");
        }
        let list = r#"["EUR:gone","EUR","AUD:skinport"]"#;
        test.db.set_cached(TRACKED_SCOPES_KEY, list).unwrap();
        assert_eq!(ids(&scopes), ["USD:buff163", "AUD:skinport"]);
    }
}

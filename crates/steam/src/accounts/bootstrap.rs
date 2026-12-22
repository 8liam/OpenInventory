use oi_core::storage::config::LOGIN_COOLDOWN_KEY;

use super::{AccountStore, AccountsError, SavedSession, SessionStore, login_cooldown_key};

/// Brings a pre-multi-account data directory up to date and returns every account that has a
/// saved login. Safe to run on every start: the legacy session moves once, and rows already
/// keyed by SteamID (units, value history, case history) need no change to stay with it.
///
/// Blocks on disk and database work.
pub fn bootstrap_accounts(
    store: &dyn AccountStore,
    sessions: &SessionStore,
) -> Result<Vec<SavedSession>, AccountsError> {
    if let Some(migrated) = sessions.migrate_legacy()? {
        // A throttle recorded under the old single key still applies to that account.
        let cooldown = store.cached_stale(LOGIN_COOLDOWN_KEY)?;
        if let Some(cooldown) = cooldown.filter(|value| !value.is_empty()) {
            store.set_cached(&login_cooldown_key(&migrated.steam_id), &cooldown)?;
        }
    }
    let saved = sessions.list_saved()?;
    for session in &saved {
        store.add_account(&session.steam_id)?;
    }
    Ok(saved)
}

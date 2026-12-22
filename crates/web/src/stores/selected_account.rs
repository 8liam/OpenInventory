use super::{Persisted, Store};
use oi_core::accounts::config::SELECTED_ACCOUNT_STORAGE_KEY;

/// What the user last picked: a SteamID or `all`. It is checked against the live accounts before
/// use, by `use_account_scope`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedAccount(Option<String>);

/// Kept apart from the settings so adding it can't invalidate anyone's saved settings.
pub static SELECTED_ACCOUNT: Store<SelectedAccount> = Store::new();

impl SelectedAccount {
    pub fn as_deref(&self) -> Option<&str> {
        self.0.as_deref()
    }
}

impl Persisted for SelectedAccount {
    const KEY: &'static str = SELECTED_ACCOUNT_STORAGE_KEY;

    fn parse(stored: Option<&str>) -> Self {
        Self(stored.map(str::to_owned))
    }

    fn to_stored(&self) -> Option<String> {
        self.0.clone()
    }
}

/// Looks at one account, or at every one with `ALL_ACCOUNTS`.
pub fn select_account(scope: &str) {
    SELECTED_ACCOUNT.set(SelectedAccount(Some(scope.to_owned())));
}

/// Scope value that aggregates every account (only read-only views accept it).
pub const ALL_ACCOUNTS: &str = "all";

/// A SteamID64 as a decimal string has exactly this many digits.
pub const STEAM_ID_DIGITS: usize = 17;

pub const SELECTED_ACCOUNT_STORAGE_KEY: &str = "openinventory:selected-account";

/// Routes that can show every account at once; the others act on a single, explicit account.
pub const ALL_ACCOUNTS_ROUTES: [&str; 3] = ["/", "/items", "/watchlist"];

/// Pages that work with no account in view, so a broken account can still be fixed from them.
pub const UNGATED_ROUTES: [&str; 2] = ["/settings", "/watchlist"];

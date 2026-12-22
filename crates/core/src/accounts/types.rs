use serde::{Deserialize, Serialize};

use crate::accounts::config::STEAM_ID_DIGITS;
use crate::utils::string_enum;

string_enum! {
    /// Presets offered when tagging an account; no label means untagged.
    pub enum AccountLabel {
        Main = "main",
        Trade = "trade",
        Alt = "alt",
    }
}

/// A Steam account OpenInventory tracks. Its SteamID is the account id everywhere.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub steam_id: String,
    pub label: Option<AccountLabel>,
    /// Epoch ms the account was first added.
    pub added_at: i64,
}

/// True for a 64-bit SteamID as a decimal string. Also keeps ids safe to use in file names.
pub fn is_steam_id(text: &str) -> bool {
    text.len() == STEAM_ID_DIGITS && text.bytes().all(|byte| byte.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_seventeen_ascii_digits_are_a_steam_id() {
        assert!(is_steam_id("76561198000000000"));
        for bad in [
            "",
            "7656119800000000",
            "765611980000000000",
            "7656119800000000x",
            "../../etc/passwd1",
            "76561198000000000\n",
            "٧٦٥٦١١٩٨٠",
        ] {
            assert!(!is_steam_id(bad), "{bad:?}");
        }
    }
}

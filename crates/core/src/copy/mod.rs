//! Every string the app shows. Paths mirror the TypeScript: `COPY.settings.tabs.items` is
//! `copy::settings::tabs::ITEMS`, and copy that takes arguments is a function.

/// Declares string constants, and in tests lists them so they can be checked against the
/// TypeScript.
macro_rules! strings {
    ($($(#[$doc:meta])* $name:ident = $value:literal;)+) => {
        $($(#[$doc])* pub const $name: &str = $value;)+

        #[cfg(test)]
        pub(crate) const STRINGS: &[(&str, &str)] = &[$((stringify!($name), $value)),+];
    };
}

pub mod accounts;
pub mod cases;
pub mod dashboard;
pub mod items;
mod nouns;
pub mod settings;
mod shared;
pub mod storage;
pub mod terminal;
#[cfg(test)]
mod tests;
pub mod tradeup;
pub mod watchlist;

pub use shared::{
    account, brand, common, highlight, insights, item_columns, item_grid_card, nav, refresh,
    sign_in,
};

pub const SEARCH_DEBOUNCE_MS: u32 = 120;

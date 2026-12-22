//! Finds market items by name and adds them to the watchlist, priced in the current settings.

mod config;
mod query;
mod result;
mod view;

pub use view::{WatchlistAdded, WatchlistSearch};

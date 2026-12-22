//! Watched market items: their price, how it moved since they were added, and how many are owned.

mod change;
mod columns;
mod config;
mod view;

pub use view::{WatchlistRemoved, WatchlistTable};

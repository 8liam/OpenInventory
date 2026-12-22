//! The whole app from the click to the file. The window, the server behind it, its HTTP and live
//! connection over the loopback socket, the database and the saved logins are the real ones. Only
//! Steam and the web are made up, in [`world`], and they write down what they were asked.
//!
//! The tests beside this folder answer for the server or drive its live connection themselves.
//! These let the server speak, so they find what goes wrong between the layers.

mod accounts;
mod cases;
mod disk;
mod first_start;
mod host;
mod items;
mod pages;
mod restart;
mod running;
mod terminals;
mod tradeup;
mod tradeup_finder;
mod trouble;
mod watchlist;
mod wire;
mod wire_moves;
mod wire_plans;
mod wire_tradeup;
mod world;

use running::Running;
use world::{ADDED, MAIN, TRADE, World};

/// The item files, and the collections the catalog joins to them, as the TypeScript server does.
const ITEM_FILES: usize = oi_core::storage::config::item_data::FILES.len() + 1;
/// What stands in for the chart while an account has no value history in the prices in view.
const NO_HISTORY: &str = "History builds up as OpenInventory records an hourly snapshot while it runs. Check back later.";
const LOGIN: &str = "/api/accounts/login";
const MAIN_TOTAL: &str = "$244,190.08";
const TRADE_TOTAL: &str = "$6,618.66";
const ALL_TOTAL: &str = "$250,808.74";

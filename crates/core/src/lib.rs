//! Domain types, configuration and pure logic shared by the server and the web app.

pub mod accounts;
pub mod cases;
pub mod copy;
pub mod items;
pub mod layout;
pub mod organiser;
pub mod settings;
pub mod storage;
pub mod theme;
pub mod tradeup;
pub mod utils;
pub mod watchlist;

#[cfg(test)]
#[path = "../data_files/mod.rs"]
mod data_files;
#[cfg(test)]
mod test_support;

//! The OpenInventory HTTP API, SQLite store, catalog and prices.
//!
//! The functions here are synchronous and may take milliseconds: they read SQLite, decode
//! inventories and price them. A request handler gathers what it needs from the network first
//! ([`prices::PriceBooks`]), then does the rest in one [`blocking::run`]. See that module for why.

pub mod blocking;
pub mod cases;
pub mod clock;
pub mod compression;
pub mod config;
pub mod dashboard;
pub mod db;
mod flights;
pub mod host_guard;
pub mod http;
pub mod items;
mod json;
pub mod prices;
mod sync;
pub mod tradeup;
pub mod watchlist;

#[cfg(test)]
mod goldens;
#[cfg(test)]
mod test_support;

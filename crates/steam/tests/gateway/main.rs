//! Accounts and their gateways, against a fake Steam and Game Coordinator in process.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "tests stop at the first thing that is off"
)]

#[path = "../protocol/fake_qr.rs"]
mod fake_qr;
#[path = "../protocol/fake_steam.rs"]
mod fake_steam;
#[path = "../protocol/goldens.rs"]
mod goldens;

mod accounts;
mod connecting;
mod coordinator;
#[cfg(feature = "fixture")]
mod fixture;
mod items;
mod late_answers;
mod lost_session;
mod memory_store;
mod moves;
mod races;
mod reconnecting;
mod sign_in;
mod syncing;
mod terminals;
mod world;

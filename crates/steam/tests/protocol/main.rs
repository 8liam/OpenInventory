//! The client against a fake Steam that speaks the real frames, in process.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    reason = "tests stop at the first thing that is off"
)]

mod cookies;
mod fake_qr;
mod fake_steam;
mod gc;
mod goldens;
mod inventory;
mod live;
mod logon;
mod qr;
mod reconnect;

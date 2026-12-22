//! The OpenInventory desktop app in GPUI. The server runs in the same process, and the interface
//! talks to it over loopback.

pub mod app;
pub mod assets;
pub mod components;
mod electron;
pub mod keys;
pub mod pages;
pub mod platform;
pub mod state;
pub mod theme;
pub mod updates;
pub mod viewport;

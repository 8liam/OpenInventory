//! The OpenInventory app in GPUI. One crate, two homes: a window on the desktop with the server
//! in the same process, and a canvas in the browser that talks to the server it came from. Only
//! `platform`, `desktop` and `browser` know which one it is.

pub mod app;
pub mod assets;
#[cfg(target_family = "wasm")]
mod browser;
pub mod components;
#[cfg(not(target_family = "wasm"))]
mod desktop;
pub mod pages;
pub mod platform;
pub mod state;
pub mod theme;
pub mod viewport;

#[cfg(target_family = "wasm")]
pub use browser::run;
#[cfg(not(target_family = "wasm"))]
pub use desktop::run;

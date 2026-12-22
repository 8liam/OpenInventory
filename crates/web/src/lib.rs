//! The OpenInventory web app, compiled to WebAssembly.
//!
//! `docs/rust/web.md` explains the patterns every page and component follows.

pub mod app;
pub mod client;
pub mod components;
pub mod dom;
pub mod icons;
pub mod loaded_images;
pub mod panic_screen;
pub mod router;
pub mod routes;
pub mod signals;
pub mod stores;
pub mod view;
pub mod virtual_list;

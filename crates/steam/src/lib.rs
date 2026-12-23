//! Steam connection, QR sign-in and the CS2 Game Coordinator.
//!
//! This replaces the npm packages steam-session, steam-user and globaloffensive with the parts
//! OpenInventory uses. Start with [`QrLogin`] to get a [`RefreshToken`], then [`SteamClient`].
//!
//! On top of that, [`gateway`] keeps one account's inventory and storage units in sync and moves
//! items, and [`accounts`] holds the saved logins and one gateway for each.
//!
//! Ported from steam-session, steam-user and globaloffensive by Alex Corn (DoctorMcKay), MIT.
//! See `CREDITS.md`.

pub mod accounts;
pub mod auth;
mod blocking;
pub mod client;
mod eresult;
pub mod gateway;
pub mod gc;
pub mod item_ids;
pub mod net;
mod protobuf;
pub mod qr_code;
pub mod rename;
mod secret;
mod steam_id;
mod sync;
pub mod terminal;
#[cfg(test)]
mod testing;
mod token;
pub mod whole_file;

pub use auth::{AuthError, QrEvent, QrLogin, SignedIn};
pub use client::{EndReason, LogOnOptions, SteamClient, SteamError, SteamEvent, WebCookies};
pub use eresult::EResult;
pub use gc::{GcEvent, GcItem, ItemId};
pub use net::{CmConnector, WebSocketConnector};
pub use steam_id::SteamId;
pub use token::{RefreshToken, TokenError};

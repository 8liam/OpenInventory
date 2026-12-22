//! Steam connection, QR sign-in and the CS2 Game Coordinator.
//!
//! This replaces the npm packages steam-session, steam-user and globaloffensive with the parts
//! OpenInventory uses. Start with [`QrLogin`] to get a [`RefreshToken`], then [`SteamClient`].
//!
//! Ported from steam-session, steam-user and globaloffensive by Alex Corn (DoctorMcKay), MIT.
//! See `CREDITS.md`.

pub mod auth;
pub mod client;
mod eresult;
pub mod gc;
pub mod item_ids;
pub mod net;
mod protobuf;
pub mod qr_code;
pub mod rename;
mod secret;
mod steam_id;
pub mod terminal;
#[cfg(test)]
mod testing;
mod token;

pub use auth::{AuthError, QrEvent, QrLogin, SignedIn};
pub use client::{EndReason, LogOnOptions, SteamClient, SteamError, SteamEvent, WebCookies};
pub use eresult::EResult;
pub use gc::{GcEvent, GcItem, ItemId};
pub use net::{CmConnector, WebSocketConnector};
pub use steam_id::SteamId;
pub use token::{RefreshToken, TokenError};

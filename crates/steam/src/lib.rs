//! Steam connection, QR sign-in and the CS2 Game Coordinator.
//!
//! This replaces the npm packages steam-session, steam-user and globaloffensive with the parts
//! OpenInventory uses. Start with [`QrLogin`] to get a [`RefreshToken`], then [`SteamClient`].

pub mod auth;
mod eresult;
pub mod net;
pub mod qr_code;
mod secret;
mod steam_id;
#[cfg(test)]
mod testing;
mod token;

pub use auth::{AuthError, QrEvent, QrLogin, SignedIn};
pub use eresult::EResult;
pub use net::{CmConnector, WebSocketConnector};
pub use steam_id::SteamId;
pub use token::{RefreshToken, TokenError};

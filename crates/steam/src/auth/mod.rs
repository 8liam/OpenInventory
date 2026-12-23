//! Signing in: Steam's QR flow, and what a device tells Steam about itself.

mod config;
pub(crate) mod device;
mod qr_login;
mod service;

pub use qr_login::{QrEvent, QrLogin, SignedIn};

use crate::net::{ConnectError, FrameError};
use crate::{EResult, TokenError};

#[derive(Debug, Clone, thiserror::Error)]
pub enum AuthError {
    #[error(transparent)]
    Connect(#[from] ConnectError),
    /// Steam refused the request. The text is Steam's own when it sent one.
    #[error("{}", .message.clone().unwrap_or_else(|| .eresult.to_string()))]
    Refused {
        eresult: EResult,
        message: Option<String>,
    },
    #[error("Request {0} timed out")]
    TimedOut(&'static str),
    #[error(transparent)]
    Frame(#[from] FrameError),
    #[error(transparent)]
    Token(#[from] TokenError),
    #[error("Steam did not return a QR challenge")]
    NoChallenge,
}

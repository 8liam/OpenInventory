use std::fmt::Display;

use oi_core::storage::config::{CS2_RUNNING_MESSAGE, GC_TIMEOUT_MESSAGE};

use super::config::{message, status};

/// An error whose text is written for the user, with the HTTP status to answer with.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct UserFacingError {
    pub message: String,
    pub status: u16,
}

impl UserFacingError {
    pub fn new(message: impl Into<String>, status: u16) -> Self {
        Self {
            message: message.into(),
            status,
        }
    }

    pub(super) fn bad_request(message: impl Into<String>) -> Self {
        Self::new(message, status::BAD_REQUEST)
    }

    pub(crate) fn not_found(message: impl Into<String>) -> Self {
        Self::new(message, status::NOT_FOUND)
    }

    pub(super) fn conflict(message: impl Into<String>) -> Self {
        Self::new(message, status::CONFLICT)
    }

    /// Something of ours broke. The user can't act on `cause`, so it goes to the log.
    pub(crate) fn internal(cause: impl Display) -> Self {
        tracing::error!(%cause, "a request failed");
        Self::new(message::INTERNAL, status::INTERNAL)
    }

    pub(super) fn not_connected() -> Self {
        Self::conflict(message::NOT_CONNECTED)
    }

    pub(super) fn cs2_running() -> Self {
        Self::conflict(CS2_RUNNING_MESSAGE)
    }

    pub(super) fn gc_timeout() -> Self {
        Self::new(GC_TIMEOUT_MESSAGE, status::GATEWAY_TIMEOUT)
    }

    pub(super) fn no_web_session() -> Self {
        Self::new(message::NO_WEB_SESSION, status::GATEWAY_TIMEOUT)
    }
}

use std::io;

use axum::http::StatusCode;
use oi_steam::gateway::UserFacingError;

use super::config::message;
use crate::blocking::BlockingError;
use crate::db::DbError;
use crate::items::CollectError;

/// Why a request got no answer. Only [`Self::Refused`] is told to the user; the rest is ours, so
/// it goes to the log and the user sees "Internal error".
#[derive(Debug, thiserror::Error)]
pub(super) enum ApiFailure {
    #[error(transparent)]
    Refused(#[from] UserFacingError),
    #[error(transparent)]
    Db(#[from] DbError),
    #[error(transparent)]
    Collect(#[from] CollectError),
    #[error(transparent)]
    Blocking(#[from] BlockingError),
    #[error("a response could not be written as JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    File(#[from] io::Error),
}

impl ApiFailure {
    pub(super) fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self::Refused(UserFacingError::new(message, status.as_u16()))
    }

    pub(super) fn bad_request(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, message)
    }

    pub(super) fn conflict(message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, message)
    }

    /// The status and text to answer with.
    pub(super) fn answer(self) -> (StatusCode, String) {
        match self {
            Self::Refused(UserFacingError { message, status }) => (
                StatusCode::from_u16(status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR),
                message,
            ),
            error => {
                tracing::error!(%error, "a request failed");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    message::INTERNAL.to_owned(),
                )
            }
        }
    }
}

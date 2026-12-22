use std::time::Duration;

use crate::EResult;

pub(super) const LANGUAGE: &str = "english";
/// The current Steam chat, which every client reports.
pub(super) const CHAT_MODE: u32 = 2;

/// Steam sometimes never answers a logon.
pub(super) const LOGON_TIMEOUT: Duration = Duration::from_secs(5);
/// How long a clean logoff may take before we just hang up.
pub(super) const LOGOFF_TIMEOUT: Duration = Duration::from_secs(4);

/// Pause after a connection problem, and before logging on again after losing a session.
pub(super) const RETRY_DELAY: Duration = Duration::from_secs(1);
/// The wait after Steam puts a logon off doubles from here up to the maximum.
pub(super) const BACKOFF_MIN: Duration = Duration::from_secs(1);
pub(super) const BACKOFF_MAX: Duration = Duration::from_secs(60);
/// Failures in a row to fetch the server list before giving up.
pub(super) const DIRECTORY_ATTEMPTS: u32 = 10;

/// Logon answers that mean "try again later", not "no".
pub(super) const LOGON_RETRY_ERESULTS: &[EResult] = &[
    EResult::FAIL,
    EResult::SERVICE_UNAVAILABLE,
    EResult::TRY_ANOTHER_CM,
];
/// Reasons for losing a session that `auto_relogin` recovers from.
pub(super) const RELOGIN_ERESULTS: &[EResult] = &[
    EResult::INVALID,
    EResult::FAIL,
    EResult::NO_CONNECTION,
    EResult::SERVICE_UNAVAILABLE,
    EResult::TRY_ANOTHER_CM,
];

pub(super) const ACCESS_TOKEN_METHOD: &str = "Authentication.GenerateAccessTokenForApp#1";
/// An access token this fresh is used again for new cookies.
pub(super) const ACCESS_TOKEN_TTL: Duration = Duration::from_secs(10 * 60);
pub(super) const WEB_COOKIES_TIMEOUT: Duration = Duration::from_secs(15);

pub(super) const SESSION_ID_BYTES: usize = 12;
pub(super) const CLIENT_SESSION_ID_BYTES: usize = 8;

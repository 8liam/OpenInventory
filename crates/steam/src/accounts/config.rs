/// Where sessions lived before multi-account support: one file for the one account.
pub const LEGACY_SESSION_FILE: &str = "session.json";
pub const SESSIONS_DIR: &str = "sessions";
pub(super) const SESSION_EXTENSION: &str = ".json";
pub(super) const TEMP_SUFFIX: &str = ".tmp";

pub(super) const FILE_MODE: u32 = 0o600;
pub(super) const DIR_MODE: u32 = 0o700;

pub(super) const UNKNOWN_ACCOUNT: &str = "Unknown account";
pub(super) const APPROVE_SIGN_IN: &str = "Approve the sign-in in the Steam app…";
pub(super) const SIGN_IN_TIMED_OUT: &str = "QR login timed out. Start again.";

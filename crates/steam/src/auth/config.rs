use std::time::Duration;

pub(super) const BEGIN_QR: &str = "Authentication.BeginAuthSessionViaQR#1";
pub(super) const POLL_STATUS: &str = "Authentication.PollAuthSessionStatus#1";

pub(super) const REQUEST_TIMEOUT: Duration = Duration::from_secs(5);
/// Tries per request when the CM drops us or sends us to another one.
pub(super) const REQUEST_ATTEMPTS: u32 = 3;
/// Tries at reaching a CM that answers in time; each waits longer than the last.
pub(super) const CONNECT_ATTEMPTS: u32 = 5;

/// Used when Steam does not say how often to poll.
pub(super) const DEFAULT_POLL_INTERVAL: Duration = Duration::from_secs(5);

/// EOSType Win11, what the Windows client reports.
pub(super) const QR_OS_TYPE: i32 = 20;
/// A desktop PC.
pub(super) const QR_GAMING_DEVICE_TYPE: u32 = 1;

pub(super) const MACHINE_NAME_PREFIX: &str = "DESKTOP-";
pub(super) const MACHINE_NAME_LETTERS: usize = 7;

/// EOSType of the machine we run on, as the logon message names it.
pub(super) const OS_TYPE: i32 = if cfg!(target_os = "macos") {
    -102 // MacOSUnknown
} else if cfg!(windows) {
    16 // Win10, which is also what Windows 11 calls itself
} else {
    -203 // LinuxUnknown
};

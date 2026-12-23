use std::time::Duration;

/// Version of the CM protocol we claim to speak.
pub(crate) const PROTOCOL_VERSION: u32 = 65_580;

/// The public Steam network, as opposed to the one for mainland China.
pub(crate) const REALM: u32 = 1;
pub(super) const DIRECTORY_REALM: &str = "steamglobal";
pub(super) const DIRECTORY_TYPE: &str = "websockets";

pub(super) const DIRECTORY_URL: &str = "https://api.steampowered.com/ISteamDirectory/GetCMListForConnect/v1/?format=json&cmtype=websockets&cellid=";
pub(super) const DIRECTORY_TIMEOUT: Duration = Duration::from_secs(10);
pub(super) const DIRECTORY_TTL: Duration = Duration::from_secs(5 * 60);
pub(super) const DIRECTORY_USER_AGENT: &str = "Valve/Steam HTTP Client 1.0";

/// The most a zipped frame may unzip to: what the websocket takes for one that is not zipped. The
/// inventory is by far the largest thing Steam sends, and with its 1000 items it is about 1 MB.
pub(super) const UNZIPPED_MAX: u32 = 64 * 1024 * 1024;

/// We pick at random among this many of the least loaded CMs.
pub(super) const CM_CHOICES: usize = 5;
/// How long a CM that dropped us before the logon is left alone.
pub(super) const CM_AVOID_TTL: Duration = Duration::from_secs(2 * 60);

/// The first connect timeout; it doubles after every timeout up to the maximum.
pub(super) const CONNECT_TIMEOUT_MIN: Duration = Duration::from_secs(1);
pub(super) const CONNECT_TIMEOUT_MAX: Duration = Duration::from_secs(10);

pub(super) const PING_INTERVAL: Duration = Duration::from_secs(30);
/// The connection is dead after this many pings with nothing received in between.
pub(super) const MAX_SILENT_PINGS: u32 = 3;

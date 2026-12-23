//! Server settings, and the constants of the HTTP layer.

use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

/// What a request has to present. `Debug` hides it.
#[derive(Clone, PartialEq, Eq)]
pub struct Password(String);

impl Password {
    pub const fn new(password: String) -> Self {
        Self(password)
    }

    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Password {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[redacted]")
    }
}

#[derive(Clone, Debug)]
pub struct ServerSettings {
    pub data_dir: PathBuf,
    /// Every request but the one for health must present it via HTTP basic auth.
    pub password: Password,
    /// Gzip large text bodies. Of no use where the client is on this machine.
    pub compress: bool,
}

/// An ISO 4217 currency code as the price endpoints accept it.
pub fn is_currency_code(text: &str) -> bool {
    text.len() == 3 && text.bytes().all(|byte| byte.is_ascii_uppercase())
}

/// C0 control characters and DEL; user-supplied names must not contain them.
pub fn is_control_character(character: char) -> bool {
    character.is_ascii_control()
}

pub const JSON_CONTENT_TYPE: &str = "application/json";

/// Stops nginx-style reverse proxies from buffering the snapshot stream.
pub const SSE_HEADERS: [(&str, &str); 4] = [
    ("content-type", "text/event-stream"),
    ("cache-control", "no-cache"),
    ("connection", "keep-alive"),
    ("x-accel-buffering", "no"),
];

pub mod server_limits {
    use super::Duration;

    /// Minimum gap between persisted value snapshots.
    pub const SNAPSHOT_INTERVAL: Duration = Duration::from_secs(60 * 60);
    pub const SNAPSHOT_RETENTION: Duration = Duration::from_secs(730 * 24 * 60 * 60);
    /// Lets unit contents finish loading before the first background snapshot.
    pub const SNAPSHOT_INITIAL_DELAY: Duration = Duration::from_secs(90);
    /// How long in-flight requests (e.g. SSE streams) get to finish before connections are cut.
    pub const SHUTDOWN_GRACE: Duration = Duration::from_secs(5);
    pub const BASIC_AUTH_REALM: &str = "OpenInventory";
    /// How long a client may take to send its headers, and then its body. Node's defaults.
    pub const HEADERS_TIMEOUT: Duration = Duration::from_secs(60);
    pub const BODY_TIMEOUT: Duration = Duration::from_secs(300);
}

/// Hostnames that are accepted. A DNS-rebinding page needs a name whose
/// public DNS it controls, so names that never resolve through public DNS are safe: loopback,
/// mDNS (`.local`), RFC 8375 home networks, ICANN's private-use `.internal` and Tailscale
/// MagicDNS. IP literals and single-label names (`nas`) are accepted
/// separately. A leading dot matches any subdomain.
pub const DEFAULT_ALLOWED_HOSTS: [&str; 6] = [
    "localhost",
    ".localhost",
    ".local",
    ".home.arpa",
    ".internal",
    ".ts.net",
];

/// Hardening headers set on every response at the top of the request handler.
pub const SECURITY_HEADERS: [(&str, &str); 3] = [
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "no-referrer"),
    ("x-frame-options", "DENY"),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_password_is_not_printed() {
        let password = Password::new("hunter2".to_owned());
        assert!(!format!("{password:?}").contains("hunter2"));
    }
}

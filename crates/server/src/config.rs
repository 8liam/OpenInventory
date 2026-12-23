//! Server settings from the environment, and the constants of the HTTP layer.

use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

const DEFAULT_PORT: &str = "4174";
const DEFAULT_HOST: &str = "127.0.0.1";
const DEFAULT_DATA_FOLDER: &str = ".openinventory";
const ALLOWED_HOSTS_SEPARATOR: char = ',';

/// Everything configurable through the environment, in one place.
pub mod env {
    pub const HOST: &str = "OPENINVENTORY_HOST";
    pub const PORT: &str = "OPENINVENTORY_PORT";
    pub const DATA_DIR: &str = "OPENINVENTORY_DATA_DIR";
    pub const PASSWORD: &str = "OPENINVENTORY_PASSWORD";
    pub const WEB_DIR: &str = "OPENINVENTORY_WEB_DIR";
    pub const ALLOWED_HOSTS: &str = "OPENINVENTORY_ALLOWED_HOSTS";
    pub const COMPRESSION: &str = "OPENINVENTORY_COMPRESSION";
}

/// [`env::COMPRESSION`] set to this sends every body uncompressed (the desktop app, over
/// loopback).
pub const COMPRESSION_OFF: &str = "off";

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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServerSettings {
    pub host: String,
    pub port: u16,
    pub data_dir: PathBuf,
    /// When set, every request must present it via HTTP basic auth.
    pub password: Option<Password>,
    /// Checks the host too when there is a password. A web server's own name need not be listed then,
    /// but the desktop app has only the one address.
    pub always_check_host: bool,
    /// Directory of the built web app to serve; `None` in dev (Vite serves it).
    pub web_dir: Option<PathBuf>,
    /// Extra hostnames accepted without a password; a leading dot matches subdomains.
    pub allowed_hosts: Vec<String>,
    /// Gzip large text bodies; off only where the client is on this machine.
    pub compress: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum SettingsError {
    #[error("{} must be a positive integer", env::PORT)]
    Port,
    #[error("No home folder found. Set {}.", env::DATA_DIR)]
    NoHome,
}

impl ServerSettings {
    /// Reads the settings through `variable`, which returns an environment variable's value.
    pub fn read(variable: impl Fn(&str) -> Option<String>) -> Result<Self, SettingsError> {
        let filled = |name| variable(name).filter(|value| !value.is_empty());
        let port = variable(env::PORT).unwrap_or_else(|| DEFAULT_PORT.to_owned());
        let data_dir = match variable(env::DATA_DIR) {
            Some(dir) => PathBuf::from(dir),
            None => std::env::home_dir()
                .ok_or(SettingsError::NoHome)?
                .join(DEFAULT_DATA_FOLDER),
        };
        Ok(Self {
            host: variable(env::HOST).unwrap_or_else(|| DEFAULT_HOST.to_owned()),
            port: parse_port(&port).ok_or(SettingsError::Port)?,
            data_dir,
            password: filled(env::PASSWORD).map(Password::new),
            always_check_host: false,
            web_dir: filled(env::WEB_DIR).map(PathBuf::from),
            compress: variable(env::COMPRESSION).as_deref() != Some(COMPRESSION_OFF),
            allowed_hosts: parse_hosts(&variable(env::ALLOWED_HOSTS).unwrap_or_default()),
        })
    }

    pub fn from_env() -> Result<Self, SettingsError> {
        // Lossy, as Node: dropping a password that isn't UTF-8 would leave the server open.
        Self::read(|name| Some(std::env::var_os(name)?.to_string_lossy().into_owned()))
    }
}

fn parse_port(text: &str) -> Option<u16> {
    text.trim().parse().ok().filter(|port| *port > 0)
}

fn parse_hosts(list: &str) -> Vec<String> {
    list.split(ALLOWED_HOSTS_SEPARATOR)
        .map(|entry| without_port(&entry.trim().to_lowercase()).to_owned())
        .filter(|entry| !entry.is_empty())
        .collect()
}

/// Drops a `:port` written on an allowed-host entry; the guard compares hostnames only.
fn without_port(entry: &str) -> &str {
    match entry.rsplit_once(':') {
        Some((host, port)) if !port.is_empty() && port.bytes().all(|b| b.is_ascii_digit()) => host,
        _ => entry,
    }
}

/// An ISO 4217 currency code as the price endpoints accept it.
pub fn is_currency_code(text: &str) -> bool {
    text.len() == 3 && text.bytes().all(|byte| byte.is_ascii_uppercase())
}

/// C0 control characters and DEL; user-supplied names must not contain them.
pub fn is_control_character(character: char) -> bool {
    character.is_ascii_control()
}

/// Cache-control for responses that must be revalidated before every reuse.
pub const NO_CACHE: &str = "no-cache";

/// Cache-control for fingerprinted build assets, whose URL changes whenever their content does.
pub const IMMUTABLE_CACHE: &str = "public, max-age=31536000, immutable";

/// Content type for static files whose extension is not in [`MIME_TYPES`].
pub const DEFAULT_CONTENT_TYPE: &str = "application/octet-stream";

pub const TEXT_PLAIN: &str = "text/plain; charset=utf-8";
pub const JSON_CONTENT_TYPE: &str = "application/json";

pub const WASM_CONTENT_TYPE: &str = "application/wasm";
pub const HTML_CONTENT_TYPE: &str = "text/html; charset=utf-8";

/// Body of the 404 for a static path that resolves to no file.
pub const STATIC_NOT_FOUND_BODY: &str = "Not found";

/// Stops nginx-style reverse proxies from buffering the snapshot stream.
pub const SSE_HEADERS: [(&str, &str); 4] = [
    ("content-type", "text/event-stream"),
    ("cache-control", NO_CACHE),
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

/// Content types for static files, keyed by lowercase extension; anything else is
/// [`DEFAULT_CONTENT_TYPE`].
pub const MIME_TYPES: [(&str, &str); 18] = [
    (".html", HTML_CONTENT_TYPE),
    (".js", "text/javascript; charset=utf-8"),
    (".mjs", "text/javascript; charset=utf-8"),
    (".css", "text/css; charset=utf-8"),
    (".txt", TEXT_PLAIN),
    (".json", JSON_CONTENT_TYPE),
    (".map", JSON_CONTENT_TYPE),
    (".webmanifest", "application/manifest+json"),
    (".svg", "image/svg+xml"),
    (".png", "image/png"),
    (".jpg", "image/jpeg"),
    (".jpeg", "image/jpeg"),
    (".gif", "image/gif"),
    (".webp", "image/webp"),
    (".avif", "image/avif"),
    (".ico", "image/x-icon"),
    (".woff2", "font/woff2"),
    // Browsers only compile a module while it downloads when it has this type.
    (".wasm", WASM_CONTENT_TYPE),
];

/// Hostnames always accepted when no password is set. A DNS-rebinding page needs a name whose
/// public DNS it controls, so names that never resolve through public DNS are safe: loopback,
/// mDNS (`.local`), RFC 8375 home networks, ICANN's private-use `.internal` and Tailscale
/// MagicDNS. IP literals and single-label names (`nas`, a Docker service) are accepted
/// separately. A leading dot matches any subdomain.
pub const DEFAULT_ALLOWED_HOSTS: [&str; 6] = [
    "localhost",
    ".localhost",
    ".local",
    ".home.arpa",
    ".internal",
    ".ts.net",
];

/// Process exit codes: a drained shutdown versus one forced by a repeated signal.
pub mod exit_code {
    pub const CLEAN: u8 = 0;
    pub const FORCED: u8 = 1;
}

/// Hardening headers set on every response at the top of the request handler.
pub const SECURITY_HEADERS: [(&str, &str); 3] = [
    ("x-content-type-options", "nosniff"),
    ("referrer-policy", "no-referrer"),
    ("x-frame-options", "DENY"),
];

#[cfg(test)]
mod tests {
    use super::*;

    fn with(name: &'static str, value: &'static str) -> Result<ServerSettings, SettingsError> {
        ServerSettings::read(|asked| (asked == name).then(|| value.to_owned()))
    }

    #[test]
    fn an_empty_environment_gives_the_defaults() {
        let settings = ServerSettings::read(|_| None).unwrap();
        assert_eq!(settings.host, "127.0.0.1");
        assert_eq!(settings.port, 4174);
        assert!(settings.data_dir.ends_with(".openinventory"));
        assert_eq!(settings.password, None);
        assert_eq!(settings.web_dir, None);
        assert!(settings.allowed_hosts.is_empty());
        assert!(settings.compress);
    }

    #[test]
    fn compression_is_on_unless_the_environment_turns_it_off() {
        assert!(!with(env::COMPRESSION, "off").unwrap().compress);
        assert!(with(env::COMPRESSION, "on").unwrap().compress);
    }

    #[test]
    fn a_port_must_be_a_positive_integer() {
        assert_eq!(with(env::PORT, "8080").unwrap().port, 8080);
        for bad in ["", "0", "-1", "80.5", "http"] {
            let error = with(env::PORT, bad).unwrap_err();
            assert_eq!(
                error.to_string(),
                "OPENINVENTORY_PORT must be a positive integer"
            );
        }
    }

    #[test]
    fn an_empty_password_is_no_password() {
        assert_eq!(with(env::PASSWORD, "").unwrap().password, None);
        let set = with(env::PASSWORD, "hunter2").unwrap();
        assert!(!format!("{set:?}").contains("hunter2"));
        assert_eq!(set.password, Some(Password::new("hunter2".to_owned())));
    }

    #[test]
    fn allowed_hosts_are_trimmed_lowercased_and_stripped_of_a_port() {
        let settings = with(env::ALLOWED_HOSTS, " NAS.lan:3000 , .Home.Example ,,").unwrap();
        assert_eq!(settings.allowed_hosts, ["nas.lan", ".home.example"]);
    }
}

//! The desktop app's constants, and the few messages it shows itself.

use std::time::Duration;

use tauri::window::Color;

use crate::server::RestartPolicy;

pub const APP_NAME: &str = "OpenInventory";

/// The folder the Electron app kept its data in, inside the system's settings folder. It stays
/// there: the database and the Steam sessions are in it.
pub const USER_DATA_FOLDER: &str = "openinventory";
pub const DATA_FOLDER: &str = "data";
/// The built web app, inside the bundle's resources.
pub const WEB_FOLDER: &str = "web";

pub const SERVER_HOST: &str = "127.0.0.1";

/// The server port is saved so the app's origin, and its localStorage, survive relaunches.
pub mod server_port {
    pub const FILE_NAME: &str = "server-port.json";
    pub const MIN: u16 = 1024;
}

pub mod window {
    use super::Color;

    pub const LABEL: &str = "main";
    pub const SIZE: (f64, f64) = (1360.0, 900.0);
    pub const MIN_SIZE: (f64, f64) = (960.0, 640.0);
    pub const BACKGROUND: Color = Color(0x0b, 0x0b, 0x0f, 0xff);
}

/// Content runs under the title bar; traffic lights float over the sidebar.
#[cfg(target_os = "macos")]
pub mod mac_window {
    pub const TRAFFIC_LIGHTS: (f64, f64) = (16.0, 14.0);

    /// What WKWebView sends by default, and the token the web app looks for to adapt its chrome
    /// (see `index.html`). A user agent can only be replaced whole.
    pub const USER_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) \
        AppleWebKit/605.1.15 (KHTML, like Gecko) OpenInventoryDesktop/mac";

    /// The web app marks what moves the window with a CSS property only Chromium knows. Tauri goes
    /// by an attribute, read after this has run.
    pub const DRAG_REGIONS: &str = r#"
        addEventListener("mousedown", (event) => {
          if (!(event.target instanceof Element)) return;
          const region = event.target.closest('[class*="[-webkit-app-region:drag]"]');
          region?.setAttribute("data-tauri-drag-region", "deep");
        }, true);
    "#;
}

/// URL schemes that may be handed to the OS browser.
pub const EXTERNAL_SCHEMES: [&str; 2] = ["https", "http"];

/// The one non-web link that may leave the app: CS2's inspect command. Steam passes the whole tail
/// to the game as launch arguments, so after the exact prefix only the server's uppercase hex is
/// allowed.
pub const INSPECT_LINK_PREFIX: &str = "steam://run/730//+csgo_econ_action_preview%20";

pub const STARTUP_TIMEOUT: Duration = Duration::from_secs(20);
/// How long quitting waits for the server. It cuts its own connections after five seconds.
pub const SHUTDOWN_TIMEOUT: Duration = Duration::from_secs(8);

/// Recovery for a server that dies after startup.
pub const SERVER_RESTART: RestartPolicy = RestartPolicy {
    max_attempts: 3,
    delay: Duration::from_millis(500),
    stable_uptime: Duration::from_secs(60),
};

pub mod updates {
    use super::Duration;

    pub const RELEASES_URL: &str = "https://github.com/8liam/OpenInventory/releases/latest";
    pub const CHECK_INTERVAL: Duration = Duration::from_secs(6 * 60 * 60);
}

pub mod message {
    pub const SERVER_STOPPED: &str =
        "The local server stopped and could not be restarted. OpenInventory will close.";
    pub const STARTUP_FAILED: &str = "OpenInventory could not start its local server.";

    pub const UPDATE_READY: &str = "Update ready";
    pub const UPDATE_READY_DETAIL: &str =
        "Restart now to install it, or it will install the next time you quit.";
    pub const RESTART: &str = "Restart now";
    pub const LATER: &str = "Later";

    pub const UPDATE_AVAILABLE: &str = "Update available";
    pub const UPDATE_AVAILABLE_DETAIL: &str = "Download the latest release to update.";
    pub const DOWNLOAD: &str = "Open download page";
    pub const DISMISS: &str = "Not now";

    pub const DOWNLOAD_FAILED: &str = "The file could not be saved.";
}

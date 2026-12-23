//! The numbers and words of the Electron app that this one still needs.

use std::time::Duration;

/// The environment variable that moves the data folder.
pub const DATA_DIR: &str = "OPENINVENTORY_DATA_DIR";
pub const APP_ID: &str = "openinventory";

pub const WINDOW_SIZE: (f32, f32) = (1360.0, 900.0);
/// The narrowest layout there is a design for.
pub const SMALLEST_WINDOW: (f32, f32) = (390.0, 560.0);
/// What the system draws around the window, which GPUI's sizes and places are without.
pub struct Frame {
    pub top: f32,
    pub side: f32,
    pub bottom: f32,
}

pub const FRAME: Frame = if cfg!(target_os = "macos") {
    // Content runs under the title bar.
    Frame {
        top: 0.0,
        side: 0.0,
        bottom: 0.0,
    }
} else if cfg!(windows) {
    // 31 above and 8 below, and GPUI puts half of the two on each end.
    Frame {
        top: 20.0,
        side: 8.0,
        bottom: 20.0,
    }
} else {
    // As large as the Linux desktops have it.
    Frame {
        top: 40.0,
        side: 8.0,
        bottom: 8.0,
    }
};
/// What the window shows before the app does.
pub const WINDOW_BACKGROUND: u32 = 0x000b_0b0f;
/// Content runs under the title bar, and the window's buttons lie on the sidebar.
pub const MAC_BUTTONS: (f32, f32) = (16.0, 14.0);

pub const NOTICE_SIZE: (f32, f32) = (460.0, 220.0);

/// How often to look whether the Electron app has quit.
pub const OLD_APP_POLL: Duration = Duration::from_millis(500);
/// Its updater starts the new version while it is still quitting. That long, nobody is told.
pub const OLD_APP_QUIET_POLLS: u32 = 6;

pub mod message {
    pub const STARTUP_FAILED: &str = "OpenInventory could not start its local server.";
    pub const SERVER_STOPPED: &str =
        "The local server stopped and could not be restarted. OpenInventory will close.";
    pub const OK: &str = "OK";

    pub const OLD_APP_RUNS: &str = "The previous version of OpenInventory is still open.\n\n\
        Both use the same data and the same Steam sign-ins, so only one can run at a time. Quit \
        the previous version, and this one opens by itself.";
    pub const CANCEL: &str = "Cancel";
}

use std::time::Duration;

/// What a person downloads from.
pub const RELEASES_PAGE: &str = "https://github.com/8liam/OpenInventory/releases/latest";
/// The files of the newest release. GitHub leaves drafts and prereleases out.
pub const NEWEST_FILES: &str = "https://github.com/8liam/OpenInventory/releases/latest/download/";
/// The files of one release, below `v<version>/`.
pub const FILES: &str = "https://github.com/8liam/OpenInventory/releases/download/";
/// Everything GitHub serves a release's files from. Nothing else is asked.
pub const HOSTS: [&str; 3] = [
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
];
pub const MAX_REDIRECTS: usize = 5;
/// For an answer, and then for each part of it.
pub const PATIENCE: Duration = Duration::from_secs(60);
pub const CHECK_INTERVAL: Duration = Duration::from_hours(6);

/// The real one has about 900 bytes.
pub const MANIFEST_LIMIT: u64 = 64 * 1024;
/// The Electron app had 130 MB.
pub const PACKAGE_LIMIT: u64 = 400 * 1024 * 1024;
/// How every file of a release is called at the front.
pub const PACKAGE_PREFIX: &str = "OpenInventory-";

/// The folder the Electron app kept its updates in, so what it left behind goes with the first check.
pub const CACHE_FOLDER: &str = "openinventory-updater";

pub const READY_TITLE: &str = "Update ready";
pub const READY_DETAIL: &str =
    "Restart now to install it, or it will install the next time you quit.";
pub const RESTART: &str = "Restart now";
pub const LATER: &str = "Later";
pub const AVAILABLE_TITLE: &str = "Update available";
pub const AVAILABLE_DETAIL: &str = "Download the latest release to update.";
pub const DOWNLOAD: &str = "Open download page";
pub const DISMISS: &str = "Not now";

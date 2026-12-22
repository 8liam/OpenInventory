//! The drawings that are part of the app: icons, the logo and the thumbnail pattern.

use gpui::{AssetSource, Result, SharedString};
use std::borrow::Cow;

/// Declares each drawing's path and embeds its file under it.
macro_rules! drawings {
    ($($(#[$doc:meta])* $name:ident = $file:literal;)+) => {
        /// The paths to give to `icon`.
        pub mod icons {
            $($(#[$doc])* pub const $name: &str = $file;)+
        }

        const DRAWINGS: &[(&str, &[u8])] =
            &[$(($file, include_bytes!(concat!("../assets/", $file)))),+];
    };
}

drawings! {
    ACCOUNTS = "icons/arrow-left-right.svg";
    APPEARANCE = "icons/palette.svg";
    ARROW_DOWN = "icons/arrow-down.svg";
    ARROW_UP = "icons/arrow-up.svg";
    BOXES = "icons/boxes-light.svg";
    CHECK = "icons/check.svg";
    CHECK_BOLD = "icons/check-bold.svg";
    CIRCLE_HELP = "icons/circle-help.svg";
    CIRCLE_CHECK = "icons/circle-check.svg";
    CIRCLE_X = "icons/circle-x.svg";
    /// The triangle before what can be opened.
    CLOSED = "icons/triangle-right-solid.svg";
    CLOUD_OFF = "icons/cloud-off.svg";
    DATABASE = "icons/database.svg";
    DASHBOARD = "icons/layout-dashboard-light.svg";
    DOWN = "icons/chevron-down-bold.svg";
    DOWNLOAD = "icons/download.svg";
    EYE = "icons/eye-light.svg";
    EXTERNAL_LINK = "icons/external-link.svg";
    /// The rays of the flash behind the chosen theme's grenade.
    FLASH_RAYS_LONG = "flash-rays-long.svg";
    FLASH_RAYS_SHORT = "flash-rays-short.svg";
    FINGERPRINT = "icons/fingerprint-pattern.svg";
    GEM = "icons/gem.svg";
    IMAGE_OFF = "icons/image-off.svg";
    GRID = "icons/layout-grid.svg";
    LAPTOP = "icons/laptop-light.svg";
    LIST = "icons/list.svg";
    LIST_CHECKS = "icons/list-checks.svg";
    LOGO = "logo.svg";
    MONEY = "icons/banknote.svg";
    MINUS_BOLD = "icons/minus-bold.svg";
    NOTE = "icons/notebook-pen.svg";
    /// The triangle before what is open.
    OPEN = "icons/triangle-down-solid.svg";
    PACKAGE = "icons/package-light.svg";
    PACKAGE_BOLD = "icons/package.svg";
    PACKAGE_OPEN = "icons/package-open-light.svg";
    PACKAGE_SEARCH = "icons/package-search.svg";
    PENCIL = "icons/pencil.svg";
    PLAY = "icons/play.svg";
    PLUS = "icons/plus.svg";
    REFRESH = "icons/refresh-cw.svg";
    RIGHT = "icons/chevron-right.svg";
    RULER = "icons/ruler.svg";
    SCAN = "icons/scan-search.svg";
    SEARCH = "icons/search.svg";
    SEARCH_EMPTY = "icons/search-x.svg";
    SETTINGS = "icons/settings-light.svg";
    SPARKLE = "icons/sparkle.svg";
    STICKER = "icons/sticker.svg";
    /// The contour lines behind an item's picture.
    TOPOGRAPHY = "item-thumb-topo.svg";
    TRASH = "icons/trash.svg";
    TRADE = "icons/arrow-left-right-light.svg";
    UNPLUG = "icons/unplug.svg";
    UNFOLD = "icons/chevrons-up-down.svg";
    UP = "icons/chevron-up-bold.svg";
    USER = "icons/user-round.svg";
    USERS = "icons/users.svg";
    WARNING = "icons/triangle-alert.svg";
    X = "icons/x.svg";
}

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let drawing = DRAWINGS.iter().find(|(name, _)| *name == path);
        Ok(drawing.map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        let names = DRAWINGS.iter().map(|(name, _)| *name);
        Ok(names
            .filter(|name| name.starts_with(path))
            .map(SharedString::new_static)
            .collect())
    }
}

use gpui::Rgba;

/// The families the bundled files are named after. macOS has its own interface font; the other
/// desktops get ours.
pub mod fonts {
    #[cfg(target_os = "macos")]
    pub const SANS: &str = ".SystemUIFont";
    #[cfg(not(target_os = "macos"))]
    pub const SANS: &str = "Inter";
    pub const MONO: &str = "JetBrains Mono";
    /// Prices read like a ledger: serif, lining, tabular.
    pub const DISPLAY: &str = "Newsreader";
}

const fn gray(level: f32) -> Rgba {
    Rgba {
        r: level,
        g: level,
        b: level,
        a: 1.0,
    }
}

pub(super) const BLACK: Rgba = gray(0.0);

/// The strong border is this share of the text colour in dark mode, and a token of its own in
/// light mode.
pub(super) const BORDER_STRONG_SHARE: f32 = 0.12;
pub(super) const LIGHT_BORDER_STRONG: &str = "--input";
/// Hovered solid buttons keep this much of their colour and turn the rest black.
pub(super) const HOVER_SHARE: f32 = 0.88;

/// Selected text lies on this much of the accent. The editor keeps the colour of the letters, so a
/// solid fill would hide them.
pub(super) const SELECTION_SHARE: f32 = 0.35;

/// How much of the text colour is in an empty place of a storage unit, in dark mode.
pub(super) const EMPTY_SLOT_SHARE: f32 = 0.1;

/// Thumbnail tints, for light and dark.
pub(super) const THUMB_BASE_SHARE: [f32; 2] = [0.12, 0.18];
pub(super) const THUMB_LINE_SHARE: [f32; 2] = [0.65, 1.0];
/// `#6b6b6b` and `#818181`, for items without a rarity.
pub(super) const NEUTRAL_THUMB: [Rgba; 2] = [gray(107.0 / 255.0), gray(129.0 / 255.0)];

/// An unticked box, for light and dark. React leaves it to the browser, which has the same greys in
/// every palette: these are `#ffffff` in `#767676`, and `#3b3b3b` in `#858585`.
pub(super) const BOX_FILL: [Rgba; 2] = [gray(1.0), gray(59.0 / 255.0)];
pub(super) const BOX_BORDER: [Rgba; 2] = [gray(118.0 / 255.0), gray(133.0 / 255.0)];
/// One that cannot be ticked: `#f8f8f8` and `#393939`, with this much of the border over it.
pub(super) const DISABLED_BOX_FILL: [Rgba; 2] = [gray(248.0 / 255.0), gray(57.0 / 255.0)];
pub(super) const DISABLED_BOX_BORDER_SHARE: [f32; 2] = [0.28, 0.4];

/// How much of the text colour is in each wear zone, for light and dark. The page is the rest.
pub(super) const WEAR_FILL_SHARES: [[f32; 5]; 2] =
    [[1.0, 0.65, 0.43, 0.19, 0.08], [1.0, 0.61, 0.35, 0.20, 0.12]];

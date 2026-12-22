//! Data-visualisation colours. UI chrome stays monotone plus lime; charts get their own palette.
//! Values are mirrored as CSS tokens (`--chart-n`, `--wear-n`) in `src/index.css`, and the tests
//! check the two match and that every colour holds the rules below.

use super::super::types::ResolvedScheme;
use crate::utils::color_distance::Deficiency;

pub(crate) const CATEGORICAL_COUNT: usize = 8;
pub(crate) const WEAR_COUNT: usize = 5;

/// Eight categorical hues for Type and Location. Lightness alternates between neighbours so
/// adjacent slices separate under deuteranopia and protanopia too; none is the accent lime.
pub(crate) const fn categorical(scheme: ResolvedScheme) -> [&'static str; CATEGORICAL_COUNT] {
    match scheme {
        ResolvedScheme::Dark => [
            "#87bafd", "#c97409", "#2bd2c2", "#d8559b", "#b385fb", "#f3c935", "#0f99c9", "#fd968f",
        ],
        ResolvedScheme::Light => [
            "#0051a0", "#794402", "#179a8e", "#a82571", "#9769dc", "#a18308", "#077fa8", "#bc4945",
        ],
    }
}

/// One blue family from Factory New (strongest) to Battle-Scarred (closest to the card).
pub(crate) const fn wear(scheme: ResolvedScheme) -> [&'static str; WEAR_COUNT] {
    match scheme {
        ResolvedScheme::Dark => ["#b5e2fd", "#74ccfe", "#33b4f2", "#109bd5", "#0481b3"],
        ResolvedScheme::Light => ["#033d57", "#0a5475", "#046b96", "#0481b3", "#3c96c5"],
    }
}

/// The default palette's light card, which item-data colours are shaded against.
/// `chart_tokens` refits them for palettes whose card is closer to a colour.
pub(crate) const LIGHT_CARD: &str = "#ffffff";

/// CS2's rarity hues (Consumer to Contraband), as the inventory data carries them, plus the grey
/// for openings with no recorded rarity.
pub(crate) const RARITY_HUES: [&str; 8] = [
    "#b0c3d9", "#5e98d9", "#4b69ff", "#8847ff", "#d32ce6", "#eb4b4b", "#e4ae39", "#8b8b94",
];

/// The colour-vision deficiencies neighbouring categories must survive.
pub(crate) const DEFICIENCIES: [Deficiency; 2] = [Deficiency::Deuteranopia, Deficiency::Protanopia];

/// WCAG 1.4.11 non-text contrast for a slice, bar or legend dot against the card.
pub(crate) const MIN_CONTRAST: f64 = 3.0;
/// Oklab ΔE between neighbouring categories, with full colour vision.
pub(crate) const MIN_ADJACENT_DELTA_E: f64 = 0.15;
/// The same, as seen with deuteranopia or protanopia.
pub(crate) const MIN_ADJACENT_DEFICIENCY_DELTA_E: f64 = 0.1;
/// Oklab ΔE between neighbouring steps of the wear ramp.
pub(crate) const MIN_WEAR_STEP_DELTA_E: f64 = 0.06;

/// Light-mode darkening of item-data colours (rarity hues) that miss the contrast floor on white.
pub(super) const SHADE_STEP: f64 = 0.97;
pub(super) const SHADE_MIN_FACTOR: f64 = 0.4;
/// Oklab lightness step used to refit a colour to a palette's card, and the most it may take.
pub(super) const FIT_STEP: f64 = 0.001;
pub(super) const FIT_MAX_STEPS: u32 = 600;
/// Digits kept when a fitted colour passes through oklch, as the TypeScript's strings did.
pub(super) const LIGHTNESS_DECIMALS: usize = 4;
pub(super) const OKLCH_DECIMALS: usize = 6;

/// For a slice with no category, such as "Other". Tested at 3.5:1 or more in every palette.
pub const NEUTRAL_COLOR: &str = "var(--muted-foreground)";

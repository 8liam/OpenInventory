mod chart_palette;
mod golden;
mod palettes;

use super::{Palette, ResolvedScheme, ThemeVariant};
use crate::utils::contrast::{Rgb, contrast_ratio, parse_color};

/// The styles of the React app, whose colours the palettes have to keep.
const REACT_STYLES: &str = "fixtures/golden/react.css";

const RARITY_HUES: [&str; 7] = [
    "#b0c3d9", "#5e98d9", "#4b69ff", "#8847ff", "#d32ce6", "#eb4b4b", "#e4ae39",
];

fn color(text: &str) -> Rgb {
    parse_color(text).unwrap()
}

fn contrast(first: &str, second: &str) -> f64 {
    contrast_ratio(color(first), color(second))
}

/// Every palette in both schemes, with a label for messages.
fn variants() -> impl Iterator<Item = (&'static Palette, ResolvedScheme, String)> {
    super::palettes().flat_map(|palette| {
        ResolvedScheme::ALL.map(|scheme| {
            (
                palette,
                scheme,
                format!("{} {}", palette.id.as_str(), scheme.as_str()),
            )
        })
    })
}

fn each_variant(check: impl Fn(&ThemeVariant, ResolvedScheme, &str)) {
    for (palette, scheme, label) in variants() {
        check(palette.variant(scheme), scheme, &label);
    }
}

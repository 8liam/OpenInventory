//! Palettes, and the CSS custom properties a theme puts on the root element.

mod chart_palette;
mod palettes;
#[cfg(test)]
mod tests;
mod types;

pub use chart_palette::{NEUTRAL_COLOR, categorical_color, chart_tokens, data_color, wear_color};
pub use palettes::{get_palette, palettes};
pub use types::{ColorScheme, Palette, PaletteId, ResolvedScheme, StyleProperty, ThemeVariant};

use crate::utils::contrast::ColorError;

pub const DARK_MEDIA_QUERY: &str = "(prefers-color-scheme: dark)";
const COLOR_SCHEME_PROPERTY: &str = "color-scheme";

pub const fn resolve_color_scheme(
    color_scheme: ColorScheme,
    system_prefers_dark: bool,
) -> ResolvedScheme {
    match color_scheme {
        ColorScheme::Light => ResolvedScheme::Light,
        ColorScheme::Dark => ResolvedScheme::Dark,
        ColorScheme::System if system_prefers_dark => ResolvedScheme::Dark,
        ColorScheme::System => ResolvedScheme::Light,
    }
}

/// Everything a theme writes to the root element's style, in order. The browser side also sets
/// `data-theme` to the resolved scheme, because Tailwind's `dark:` variant keys off it, and
/// `data-palette` to the palette id.
pub fn theme_properties(
    palette: PaletteId,
    scheme: ResolvedScheme,
) -> Result<Vec<StyleProperty>, ColorError> {
    let set = |(name, value): (&str, &str)| StyleProperty {
        name: name.to_owned(),
        value: Some(value.to_owned()),
    };
    let variant = get_palette(palette).variant(scheme);
    let mut properties: Vec<_> = variant.properties().into_iter().map(set).collect();
    properties.extend(chart_tokens(palette, scheme)?);
    properties.push(set((COLOR_SCHEME_PROPERTY, scheme.as_str())));
    Ok(properties)
}

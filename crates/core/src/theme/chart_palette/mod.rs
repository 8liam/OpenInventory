pub(crate) mod config;
mod fit;

use super::palettes::get_palette;
use super::types::{PaletteId, ResolvedScheme, StyleProperty};
use crate::utils::color_distance::{darken_oklab, to_hex};
use crate::utils::contrast::{ColorError, Rgb, contrast_ratio, parse_color};
pub use config::NEUTRAL_COLOR;
use config::{
    CATEGORICAL_COUNT, LIGHT_CARD, MIN_CONTRAST, RARITY_HUES, SHADE_MIN_FACTOR, SHADE_STEP,
    WEAR_COUNT, categorical, wear,
};
use fit::{fit_ramp, fit_slices, fit_to_card};

/// The categorical token for the slice at `index`, cycling past the last colour.
pub fn categorical_color(index: usize) -> String {
    format!("var({})", categorical_token(index % CATEGORICAL_COUNT))
}

/// The wear-ramp token for step `index` (0 is Factory New), clamped to the ramp.
pub fn wear_color(index: usize) -> String {
    format!("var({})", wear_token(index.min(WEAR_COUNT - 1)))
}

fn categorical_token(index: usize) -> String {
    format!("--chart-{}", index + 1)
}

fn wear_token(index: usize) -> String {
    format!("--wear-{}", index + 1)
}

fn data_token(hex: &str) -> String {
    format!("--data-{}", hex.trim_start_matches('#').to_lowercase())
}

/// The light-card version of an item-data colour: darkened in Oklab until it clears the floor.
/// `None` when the colour already does.
fn shade_for_light(color: Rgb) -> Result<Option<Rgb>, ColorError> {
    let card = parse_color(LIGHT_CARD)?;
    let mut factor = 1.0;
    let mut shaded = None;
    while contrast_ratio(shaded.unwrap_or(color), card) < MIN_CONTRAST && factor > SHADE_MIN_FACTOR
    {
        factor *= SHADE_STEP;
        shaded = Some(darken_oklab(color, factor));
    }
    Ok(shaded)
}

/// The chart custom properties for a palette and scheme. Colours that clear the floor on the
/// palette's card keep their base value. A rarity entry without a value means [`data_color`]'s own
/// value holds.
pub fn chart_tokens(
    palette: PaletteId,
    scheme: ResolvedScheme,
) -> Result<Vec<StyleProperty>, ColorError> {
    let card = parse_color(get_palette(palette).variant(scheme).card)?;
    let parse_all = |colors: &[&str]| -> Result<Vec<Rgb>, ColorError> {
        colors.iter().map(|color| parse_color(color)).collect()
    };
    let slices = fit_slices(&parse_all(&categorical(scheme))?, card, scheme);
    let ramp = fit_ramp(&parse_all(&wear(scheme))?, card, scheme);

    let set = |name, color| StyleProperty {
        name,
        value: Some(to_hex(color)),
    };
    let mut tokens = Vec::with_capacity(slices.len() + ramp.len() + RARITY_HUES.len());
    tokens.extend(
        slices
            .iter()
            .enumerate()
            .map(|(i, color)| set(categorical_token(i), *color)),
    );
    tokens.extend(
        ramp.iter()
            .enumerate()
            .map(|(i, color)| set(wear_token(i), *color)),
    );
    for hue in RARITY_HUES {
        let color = parse_color(hue)?;
        let base = match scheme {
            ResolvedScheme::Light => shade_for_light(color)?.unwrap_or(color),
            ResolvedScheme::Dark => color,
        };
        let fitted = fit_to_card(base, card, scheme);
        let value = (fitted != base).then(|| to_hex(fitted));
        tokens.push(StyleProperty {
            name: data_token(hue),
            value,
        });
    }
    Ok(tokens)
}

/// An item-data colour (a CS2 rarity hue) made safe on the card. Dark mode keeps it exactly; in
/// light mode, a hue that misses the contrast floor on white is darkened in Oklab until it clears,
/// so the hue stays recognisable. Colours that already pass come back unchanged. Known rarity hues
/// read through a custom property so a palette with a closer card can override them.
pub fn data_color(hex: &str) -> Result<String, ColorError> {
    let base = match shade_for_light(parse_color(hex)?)? {
        Some(shaded) => format!("light-dark({}, {hex})", to_hex(shaded)),
        None => hex.to_owned(),
    };
    if RARITY_HUES.contains(&hex.to_lowercase().as_str()) {
        return Ok(format!("var({}, {base})", data_token(hex)));
    }
    Ok(base)
}

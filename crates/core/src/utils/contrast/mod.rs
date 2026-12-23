//! Colour parsing and WCAG contrast.

mod config;
#[cfg(test)]
mod tests;

use std::f64::consts::PI;

pub(crate) use config::DEGREES_PER_HALF_TURN;
use config::{
    CHANNEL_MAX, CONTRAST_OFFSET, GAMMA_DIVISOR, GAMMA_EXPONENT, GAMMA_OFFSET, HEX_RADIX,
    LINEAR_DIVISOR, LINEAR_THRESHOLD, LMS_FROM_LAB, LUMINANCE_WEIGHTS, PERCENT, RGB_FROM_LMS,
};

/// sRGB channels, 0 to 1: red, green, blue.
pub type Rgb = [f64; 3];
/// Oklab coordinates: lightness, a, b.
pub type Oklab = [f64; 3];

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ColorError {
    #[error("Unsupported colour: {0}")]
    Unsupported(String),
}

pub(crate) fn dot(weights: [f64; 3], vector: [f64; 3]) -> f64 {
    weights[0] * vector[0] + weights[1] * vector[1] + weights[2] * vector[2]
}

/// sRGB channel (0..1) to linear light.
pub fn to_linear(channel: f64) -> f64 {
    if channel <= LINEAR_THRESHOLD {
        channel / LINEAR_DIVISOR
    } else {
        ((channel + GAMMA_OFFSET) / GAMMA_DIVISOR).powf(GAMMA_EXPONENT)
    }
}

/// Linear light to an sRGB channel (0..1), clamped to the gamut.
pub fn from_linear(channel: f64) -> f64 {
    let clamped = channel.clamp(0.0, 1.0);
    if clamped <= LINEAR_THRESHOLD / LINEAR_DIVISOR {
        clamped * LINEAR_DIVISOR
    } else {
        GAMMA_DIVISOR * clamped.powf(1.0 / GAMMA_EXPONENT) - GAMMA_OFFSET
    }
}

/// Oklab to sRGB, clamped to the gamut.
pub(crate) fn rgb_from_oklab([lightness, a, b]: Oklab) -> Rgb {
    let lms =
        LMS_FROM_LAB.map(|[a_weight, b_weight]| (lightness + a_weight * a + b_weight * b).powi(3));
    RGB_FROM_LMS.map(|weights| from_linear(dot(weights, lms)))
}

fn parse_hex(value: &str) -> Option<Rgb> {
    let digits = value.strip_prefix('#')?;
    let digits: Vec<f64> = digits
        .chars()
        .map(|digit| digit.to_digit(HEX_RADIX).map(f64::from))
        .collect::<Option<_>>()?;
    let channel = |high: f64, low: f64| (high * f64::from(HEX_RADIX) + low) / CHANNEL_MAX;
    match *digits.as_slice() {
        [r, g, b] => Some([channel(r, r), channel(g, g), channel(b, b)]),
        [r1, r2, g1, g2, b1, b2] => Some([channel(r1, r2), channel(g1, g2), channel(b1, b2)]),
        _ => None,
    }
}

/// Splits a run of digits and dots off the front. A run with two dots is not a number: NaN, as in
/// the TypeScript.
fn take_number(text: &str) -> Option<(f64, &str)> {
    let end = text
        .find(|c: char| !c.is_ascii_digit() && c != '.')
        .unwrap_or(text.len());
    let (number, rest) = text.split_at(end);
    (!number.is_empty()).then(|| (number.parse().unwrap_or(f64::NAN), rest))
}

fn skip_space(text: &str) -> Option<&str> {
    let rest = text.trim_start();
    (rest.len() < text.len()).then_some(rest)
}

fn parse_oklch(value: &str) -> Option<Rgb> {
    const PREFIX: &str = "oklch(";
    let prefix = value.get(..PREFIX.len())?;
    if !prefix.eq_ignore_ascii_case(PREFIX) {
        return None;
    }
    let (lightness, rest) = take_number(value[PREFIX.len()..].trim_start())?;
    let (chroma, rest) = take_number(skip_space(rest.strip_prefix('%')?)?)?;
    let (hue, rest) = take_number(skip_space(rest)?)?;
    if rest.trim_start() != ")" {
        return None;
    }
    Some(rgb_from_oklch(lightness, chroma, hue))
}

/// `oklch(L% C H)` as sRGB channels.
pub(crate) fn rgb_from_oklch(lightness_percent: f64, chroma: f64, hue_degrees: f64) -> Rgb {
    let radians = hue_degrees * PI / DEGREES_PER_HALF_TURN;
    rgb_from_oklab([
        lightness_percent / PERCENT,
        chroma * radians.cos(),
        chroma * radians.sin(),
    ])
}

/// Parses `#rgb`, `#rrggbb` or `oklch(L% C H)` to sRGB channels in 0..1.
pub fn parse_color(color: &str) -> Result<Rgb, ColorError> {
    let value = color.trim();
    parse_hex(value)
        .or_else(|| parse_oklch(value))
        .ok_or_else(|| ColorError::Unsupported(color.to_owned()))
}

/// WCAG 2.x relative luminance.
pub fn relative_luminance(color: Rgb) -> f64 {
    dot(LUMINANCE_WEIGHTS, color.map(to_linear))
}

/// WCAG 2.x contrast ratio between two opaque colours, 1..21.
pub fn contrast_ratio(first: Rgb, second: Rgb) -> f64 {
    let (a, b) = (relative_luminance(first), relative_luminance(second));
    (a.max(b) + CONTRAST_OFFSET) / (a.min(b) + CONTRAST_OFFSET)
}

/// The colour as its nearest 8-bit channels, which is what a `#rrggbb` string can hold.
pub(crate) fn to_bytes(color: Rgb) -> [u8; 3] {
    // In range after the clamp, so the cast cannot truncate.
    color.map(|channel| (channel.clamp(0.0, 1.0) * CHANNEL_MAX).round() as u8)
}

pub(crate) fn from_bytes(bytes: [u8; 3]) -> Rgb {
    bytes.map(|byte| f64::from(byte) / CHANNEL_MAX)
}

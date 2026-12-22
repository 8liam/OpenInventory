//! Perceptual colour distance in Oklab.
//!
//! The TypeScript passes colours around as `#rrggbb`, so every step rounds to 8-bit channels. The
//! functions here that return an [`Rgb`] round the same way.

mod config;
#[cfg(test)]
mod tests;

use config::{DEUTERANOPIA, LAB_FROM_LMS, LMS_FROM_RGB, PROTANOPIA};

pub use super::contrast::Oklab;
use super::contrast::{Rgb, dot, from_bytes, from_linear, rgb_from_oklab, to_bytes, to_linear};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Deficiency {
    Deuteranopia,
    Protanopia,
}

/// Oklab coordinates of a colour.
pub fn to_oklab(color: Rgb) -> Oklab {
    let linear = color.map(to_linear);
    let lms = LMS_FROM_RGB.map(|weights| dot(weights, linear).cbrt());
    LAB_FROM_LMS.map(|weights| dot(weights, lms))
}

/// Euclidean distance in Oklab (ΔE ok). About 0.02 is a just-noticeable difference.
pub fn delta_e(first: Rgb, second: Rgb) -> f64 {
    let ([l1, a1, b1], [l2, a2, b2]) = (to_oklab(first), to_oklab(second));
    (l1 - l2).hypot(a1 - a2).hypot(b1 - b2)
}

pub(crate) fn quantise(color: Rgb) -> Rgb {
    from_bytes(to_bytes(color))
}

/// How `color` looks to someone with the given colour-vision deficiency.
pub fn simulate_deficiency(color: Rgb, deficiency: Deficiency) -> Rgb {
    let matrix = match deficiency {
        Deficiency::Deuteranopia => DEUTERANOPIA,
        Deficiency::Protanopia => PROTANOPIA,
    };
    let linear = color.map(to_linear);
    quantise(matrix.map(|weights| from_linear(dot(weights, linear))))
}

/// `#rrggbb` for sRGB channels in 0..1.
pub fn to_hex(color: Rgb) -> String {
    let [red, green, blue] = to_bytes(color);
    format!("#{red:02x}{green:02x}{blue:02x}")
}

/// Scales a colour toward black in Oklab by `factor` (1 keeps it), so hue stays put while it
/// darkens.
pub fn darken_oklab(color: Rgb, factor: f64) -> Rgb {
    quantise(rgb_from_oklab(
        to_oklab(color).map(|channel| channel * factor),
    ))
}

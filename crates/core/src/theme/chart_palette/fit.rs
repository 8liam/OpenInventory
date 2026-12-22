//! Moves the base chart colours just far enough to stay visible on a palette's card.

use std::f64::consts::PI;

use super::super::types::ResolvedScheme;
use super::config::{
    DEFICIENCIES, FIT_MAX_STEPS, FIT_STEP, LIGHTNESS_DECIMALS, MIN_ADJACENT_DEFICIENCY_DELTA_E,
    MIN_ADJACENT_DELTA_E, MIN_CONTRAST, MIN_WEAR_STEP_DELTA_E, OKLCH_DECIMALS,
};
use crate::utils::color_distance::{Oklab, delta_e, quantise, simulate_deficiency, to_oklab};
use crate::utils::contrast::{DEGREES_PER_HALF_TURN, Rgb, contrast_ratio, rgb_from_oklch};
use crate::utils::format::decimal::round_to_fixed;

const PERCENT: f64 = 100.0;

/// An 8-bit colour from Oklab coordinates, by way of the rounded `oklch()` the TypeScript wrote.
fn from_oklab([lightness, a, b]: Oklab) -> Rgb {
    let turn = DEGREES_PER_HALF_TURN * 2.0;
    let hue = (b.atan2(a) * DEGREES_PER_HALF_TURN / PI + turn) % turn;
    quantise(rgb_from_oklch(
        round_to_fixed(lightness.clamp(0.0, 1.0) * PERCENT, LIGHTNESS_DECIMALS),
        round_to_fixed(a.hypot(b), OKLCH_DECIMALS),
        round_to_fixed(hue, OKLCH_DECIMALS),
    ))
}

/// Moves Oklab lightness `steps` steps away from the card (lighter on dark, darker on light),
/// keeping hue and chroma.
fn step_away(color: Rgb, scheme: ResolvedScheme, steps: u32) -> Rgb {
    let step = match scheme {
        ResolvedScheme::Dark => FIT_STEP,
        ResolvedScheme::Light => -FIT_STEP,
    };
    let [lightness, a, b] = to_oklab(color);
    from_oklab([lightness + step * f64::from(steps), a, b])
}

/// The smallest lightness move that clears the contrast floor on `card`.
pub(super) fn fit_to_card(color: Rgb, card: Rgb, scheme: ResolvedScheme) -> Rgb {
    let mut fitted = color;
    for steps in 1..=FIT_MAX_STEPS {
        if contrast_ratio(fitted, card) >= MIN_CONTRAST {
            break;
        }
        fitted = step_away(color, scheme, steps);
    }
    fitted
}

/// Whether two neighbouring categories read as different, with and without colour vision.
fn slices_apart(first: Rgb, second: Rgb) -> bool {
    delta_e(first, second) >= MIN_ADJACENT_DELTA_E
        && DEFICIENCIES.iter().all(|kind| {
            delta_e(
                simulate_deficiency(first, *kind),
                simulate_deficiency(second, *kind),
            ) >= MIN_ADJACENT_DEFICIENCY_DELTA_E
        })
}

/// Fits each category to `card`. A fit can crowd a neighbour, so the one of the pair that already
/// stands out more moves further from the card until the two read apart again.
pub(super) fn fit_slices(colors: &[Rgb], card: Rgb, scheme: ResolvedScheme) -> Vec<Rgb> {
    let mut fitted: Vec<Rgb> = colors
        .iter()
        .map(|color| fit_to_card(*color, card, scheme))
        .collect();
    if fitted == colors {
        return fitted;
    }
    for index in 0..fitted.len() {
        let next = (index + 1) % fitted.len();
        let (a, b) = (fitted[index], fitted[next]);
        let a_stands_out = contrast_ratio(a, card) > contrast_ratio(b, card);
        let (moving, other, target) = if a_stands_out {
            (a, b, index)
        } else {
            (b, a, next)
        };
        let mut moved = moving;
        for steps in 1..=FIT_MAX_STEPS {
            if slices_apart(moved, other) {
                break;
            }
            moved = step_away(moving, scheme, steps);
        }
        fitted[target] = moved;
    }
    fitted
}

/// Evenly spaced Oklab steps from `start` to `end`, both included.
fn interpolate(start: Rgb, end: Rgb, length: usize) -> Vec<Rgb> {
    let (from, to) = (to_oklab(start), to_oklab(end));
    let last = length.saturating_sub(1);
    (0..length)
        .map(|index| {
            if index == 0 {
                return start;
            }
            if index == last {
                return end;
            }
            let t = index as f64 / last as f64;
            let mix = |channel: usize| from[channel] + (to[channel] - from[channel]) * t;
            from_oklab([mix(0), mix(1), mix(2)])
        })
        .collect()
}

fn steps_apart(ramp: &[Rgb]) -> bool {
    ramp.windows(2)
        .all(|pair| delta_e(pair[0], pair[1]) >= MIN_WEAR_STEP_DELTA_E)
}

fn fades(ramp: &[Rgb], card: Rgb) -> bool {
    ramp.windows(2)
        .all(|pair| contrast_ratio(pair[1], card) < contrast_ratio(pair[0], card))
}

/// The wear ramp for `card`. Only the failing steps move if the ramp still steps apart and fades.
/// Otherwise fitting the faint end crowds its neighbours, so the ramp is respaced between its
/// strongest step and the fitted faintest one.
pub(super) fn fit_ramp(ramp: &[Rgb], card: Rgb, scheme: ResolvedScheme) -> Vec<Rgb> {
    let each: Vec<Rgb> = ramp
        .iter()
        .map(|color| fit_to_card(*color, card, scheme))
        .collect();
    if each == ramp || (steps_apart(&each) && fades(&each, card)) {
        return each;
    }
    let (Some(first), Some(end)) = (ramp.first(), each.last()) else {
        return each;
    };
    let mut fitted = interpolate(*first, *end, ramp.len());
    for steps in 1..=FIT_MAX_STEPS {
        if steps_apart(&fitted) {
            break;
        }
        fitted = interpolate(step_away(*first, scheme, steps), *end, ramp.len());
    }
    fitted
}

//! The number half of `Intl.NumberFormat("en-US")`, for the options this app uses.

use super::config::{COMPACT_SUFFIXES, INFINITY, NAN};
use super::decimal::Decimal;

const GROUP_SIZE: usize = 3;

/// Fewest and most digits after the decimal point.
#[derive(Debug, Clone, Copy)]
pub(super) struct Precision {
    pub min: usize,
    pub max: usize,
}

impl Precision {
    pub(super) const fn fixed(digits: usize) -> Self {
        Self {
            min: digits,
            max: digits,
        }
    }
}

/// `signDisplay`: "auto" (which keeps the minus of a negative zero) or "exceptZero".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Sign {
    Negative,
    ExceptZero,
}

/// A rounded number in pieces, before any currency or percent sign.
#[derive(Debug, Default)]
pub(super) struct NumberText {
    /// "-", "+" or nothing.
    pub sign: &'static str,
    pub whole: String,
    /// Decimal point included; empty when there are no fraction digits.
    pub fraction: String,
    pub suffix: &'static str,
    pub is_finite: bool,
}

fn sign_text(value: f64, rounds_to_zero: bool, sign: Sign) -> &'static str {
    match sign {
        Sign::Negative if value.is_sign_negative() => "-",
        Sign::ExceptZero if rounds_to_zero => "",
        Sign::ExceptZero if value.is_sign_negative() => "-",
        Sign::ExceptZero => "+",
        Sign::Negative => "",
    }
}

/// Inserts commas, leaving whole parts shorter than `min_length` alone.
fn group(whole: &str, min_length: usize) -> String {
    if whole.len() < min_length {
        return whole.to_owned();
    }
    let mut grouped = String::with_capacity(whole.len() + whole.len() / GROUP_SIZE);
    for (index, digit) in whole.chars().enumerate() {
        if index > 0 && (whole.len() - index).is_multiple_of(GROUP_SIZE) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

fn non_finite(value: f64, sign: Sign) -> NumberText {
    let (sign, whole) = if value.is_nan() {
        ("", NAN)
    } else {
        (sign_text(value, false, sign), INFINITY)
    };
    NumberText {
        sign,
        whole: whole.to_owned(),
        ..NumberText::default()
    }
}

fn pieces(decimal: &Decimal, value: f64, precision: Precision, sign: Sign) -> NumberText {
    let fraction = decimal.fraction(precision.min);
    NumberText {
        sign: sign_text(value, decimal.is_zero(), sign),
        whole: decimal.whole(),
        fraction: if fraction.is_empty() {
            fraction
        } else {
            format!(".{fraction}")
        },
        suffix: "",
        is_finite: true,
    }
}

/// `value × 10^shift`, rounded and grouped.
pub(super) fn standard(value: f64, shift: i32, precision: Precision, sign: Sign) -> NumberText {
    if !value.is_finite() {
        return non_finite(value, sign);
    }
    let rounded = Decimal::shortest(value)
        .scaled(shift)
        .round_fraction(precision.max);
    let mut text = pieces(&rounded, value, precision, sign);
    text.whole = group(&text.whole, GROUP_SIZE + 1);
    text
}

/// `notation: "compact"`: 1200 becomes 1.2K. Rounding can carry into the next suffix (999,950 is
/// 1M), and compact numbers only take a comma from five digits up (1000T, then 10,000T).
pub(super) fn compact(value: f64, max_fraction_digits: usize) -> NumberText {
    if !value.is_finite() {
        return non_finite(value, Sign::Negative);
    }
    let decimal = Decimal::shortest(value);
    let scale = |exponent: i32| {
        let suffix = COMPACT_SUFFIXES
            .iter()
            .find(|(power, _)| exponent >= *power);
        suffix.copied().unwrap_or((0, ""))
    };
    let round = |power: i32| {
        decimal
            .clone()
            .scaled(-power)
            .round_fraction(max_fraction_digits)
    };

    let (mut power, mut suffix) = scale(decimal.exponent());
    let mut rounded = round(power);
    let carried = scale(rounded.exponent() + power);
    if carried.0 != power {
        (power, suffix) = carried;
        rounded = round(power);
    }
    let precision = Precision {
        min: 0,
        max: max_fraction_digits,
    };
    let mut text = pieces(&rounded, value, precision, Sign::Negative);
    text.whole = group(&text.whole, GROUP_SIZE + 2);
    text.suffix = suffix;
    text
}

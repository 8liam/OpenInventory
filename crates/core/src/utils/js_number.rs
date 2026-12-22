//! JavaScript number formatting, so JSON and CSV stay byte-compatible with the TypeScript app.

use serde::{Serialize, Serializer};
use serde_json::value::RawValue;

/// Every integer up to here is exact in an `f64` (`Number.MAX_SAFE_INTEGER`).
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;
/// Below this magnitude `serde_json` switches to an exponent, which JavaScript does later.
const SERDE_JSON_MIN_DECIMAL: f64 = 1e-5;
/// JavaScript writes the digits out while the decimal point sits in this range.
const MIN_DECIMAL_POINT: i32 = -5;
const MAX_DECIMAL_POINT: i32 = 21;
/// From here `toFixed` falls back to `toString`.
const MAX_FIXED: f64 = 1e21;

/// Adds up as `reduce((sum, value) => sum + value, 0)` does. `sum()` of nothing is -0, which
/// prints as "-$0.00".
pub fn sum(values: impl IntoIterator<Item = f64>) -> f64 {
    values.into_iter().fold(0.0, |sum, value| sum + value)
}

/// `String(value)`.
pub fn to_js_string(value: f64) -> String {
    if value.is_nan() {
        return "NaN".to_owned();
    }
    let sign = if value < 0.0 { "-" } else { "" };
    if value.is_infinite() {
        return format!("{sign}Infinity");
    }
    if value == 0.0 {
        return "0".to_owned();
    }
    // `{:e}` yields the shortest digits that round-trip, the same ones JavaScript picks.
    let scientific = format!("{:e}", value.abs());
    let (mantissa, exponent) = scientific.split_once('e').unwrap_or((&scientific, "0"));
    let digits = mantissa.replace('.', "");
    let exponent: i32 = exponent.parse().unwrap_or_default();
    format!("{sign}{}", lay_out(&digits, exponent + 1))
}

/// Places the decimal point `point` digits in, following `Number::toString`.
fn lay_out(digits: &str, point: i32) -> String {
    let count = i32::try_from(digits.len()).unwrap_or(i32::MAX);
    let zeros = |n: i32| "0".repeat(usize::try_from(n).unwrap_or_default());
    if (MIN_DECIMAL_POINT..=0).contains(&point) {
        return format!("0.{}{digits}", zeros(-point));
    }
    if (count..=MAX_DECIMAL_POINT).contains(&point) {
        return format!("{digits}{}", zeros(point - count));
    }
    if (1..count).contains(&point) {
        let (whole, fraction) = digits.split_at(usize::try_from(point).unwrap_or_default());
        return format!("{whole}.{fraction}");
    }
    let (first, rest) = digits.split_at(1);
    let dot = if rest.is_empty() { "" } else { "." };
    format!("{first}{dot}{rest}e{:+}", point - 1)
}

/// `value.toFixed(digits)`. Unlike Rust's `{:.1}`, an exact tie rounds away from zero (0.25 is
/// "0.3").
pub fn to_fixed(value: f64, digits: usize) -> String {
    if !value.is_finite() || value.abs() >= MAX_FIXED {
        return to_js_string(value);
    }
    if value == 0.0 {
        return format!("{:.digits$}", 0.0);
    }
    let sign = if value < 0.0 { "-" } else { "" };
    let magnitude = value.abs();
    // Halfway between two decimals is a whole number of 1 / (2 * 10^digits). A binary float can
    // only hit it exactly when it is an odd multiple of 1 / 2^(digits + 1).
    let halves =
        magnitude * 2_f64.powi(i32::try_from(digits).unwrap_or(i32::MAX).saturating_add(1));
    let tie = halves.rem_euclid(2.0) == 1.0;
    let rounded = if tie { magnitude.next_up() } else { magnitude };
    format!("{sign}{rounded:.digits$}")
}

/// `#[serde(serialize_with)]` for a number: `100`, not `100.0`; not finite becomes `null`.
pub fn serialize<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
    let magnitude = value.abs();
    if !value.is_finite() {
        serializer.serialize_none()
    } else if value.fract() == 0.0 && magnitude <= MAX_SAFE_INTEGER {
        serializer.serialize_i64(*value as i64)
    } else if (SERDE_JSON_MIN_DECIMAL..=MAX_SAFE_INTEGER).contains(&magnitude) {
        serializer.serialize_f64(*value)
    } else {
        RawValue::from_string(to_js_string(*value))
            .map_err(serde::ser::Error::custom)?
            .serialize(serializer)
    }
}

/// [`serialize`] for a number that may be `null`.
pub fn serialize_option<S: Serializer>(
    value: &Option<f64>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    match value {
        Some(value) => serialize(value, serializer),
        None => serializer.serialize_none(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Serialize)]
    struct Wire(#[serde(serialize_with = "serialize")] f64);

    /// Pairs recorded from `String(value)` in Node.
    const GOLDEN: &[(f64, &str)] = &[
        (0.0, "0"),
        (-0.0, "0"),
        (100.0, "100"),
        (-3.5, "-3.5"),
        (0.1 + 0.2, "0.30000000000000004"),
        (1e-6, "0.000001"),
        (0.0000015, "0.0000015"),
        (0.00001234, "0.00001234"),
        (1e-7, "1e-7"),
        (1.25e-7, "1.25e-7"),
        (123456789.125, "123456789.125"),
        (9007199254740993.0, "9007199254740992"),
        (1e20, "100000000000000000000"),
        (1e21, "1e+21"),
        (1.5e300, "1.5e+300"),
        (5e-324, "5e-324"),
    ];

    #[test]
    fn numbers_read_as_javascript_writes_them() {
        for (value, text) in GOLDEN {
            assert_eq!(to_js_string(*value), *text);
            assert_eq!(serde_json::to_string(&Wire(*value)).unwrap(), *text);
        }
    }

    #[test]
    fn to_fixed_rounds_ties_away_from_zero() {
        for (value, digits, text) in [
            (0.25, 1, "0.3"),
            (-0.25, 1, "-0.3"),
            (0.75, 1, "0.8"),
            (0.35, 1, "0.3"),
            (2.5, 0, "3"),
            (1.005, 2, "1.00"),
            (0.125, 2, "0.13"),
            (-0.04, 1, "-0.0"),
            (-0.0, 1, "0.0"),
            (1234.5678, 1, "1234.6"),
            (1e21, 1, "1e+21"),
        ] {
            assert_eq!(to_fixed(value, digits), text, "{value}");
        }
    }

    #[test]
    fn non_finite_numbers_have_no_json_form() {
        assert_eq!(to_js_string(f64::NAN), "NaN");
        assert_eq!(to_js_string(f64::NEG_INFINITY), "-Infinity");
        assert_eq!(serde_json::to_string(&Wire(f64::NAN)).unwrap(), "null");
    }

    #[test]
    fn odd_magnitudes_survive_a_json_value() {
        let value = serde_json::to_value(Wire(0.0000015)).unwrap();
        assert_eq!(value.as_f64(), Some(0.0000015));
    }
}

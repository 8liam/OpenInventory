//! Numbers, money and dates as `Intl` writes them for en-US. The locale is fixed, so this needs
//! no browser and gives the same text everywhere.

mod config;
mod date;
pub(crate) mod decimal;
mod number;
#[cfg(test)]
mod tests;

use std::collections::HashSet;

use config::{
    CHANGE_SIGN, FLOAT, FLOAT_EXACT_MAX_FRACTION_DIGITS, FLOAT_EXACT_MAX_SIGNIFICANT_DIGITS,
    FLOAT_FRACTION_DIGITS, INTEGER, NO_BREAK_SPACE, PERCENT, PERCENT_CHANCE, PERCENT_PLAIN,
    PERCENT_SHIFT, PLAIN_SIGN, RELATIVE_UNITS, currency_style,
};
pub use config::{
    COMPACT_FRACTION_DIGITS_DEFAULT, COMPACT_FRACTION_DIGITS_MAX, EMPTY_VALUE, JUST_NOW,
    JUST_NOW_MS, RELATIVE_TIME_REFRESH_MS,
};
pub use date::{format_date, format_date_time, format_timestamp};
use decimal::Decimal;
use number::{NumberText, Precision, Sign, compact, standard};

/// A formatted money amount in display pieces; see [`format_money_parts`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MoneyParts {
    pub sign: String,
    pub whole: String,
    pub fraction: String,
}

/// Puts the currency between the sign and the digits. A code (rather than a symbol) keeps a
/// no-break space from the digits, but not from "∞" or "NaN".
fn with_currency(number: NumberText, currency: &str) -> MoneyParts {
    let NumberText {
        sign,
        mut whole,
        fraction,
        suffix,
        is_finite,
    } = number;
    let symbol = currency_style(currency).symbol;
    if symbol.is_none() && is_finite {
        whole.insert(0, NO_BREAK_SPACE);
    }
    MoneyParts {
        sign: format!("{sign}{}", symbol.unwrap_or(currency)),
        whole,
        fraction: fraction + suffix,
    }
}

fn join(
    MoneyParts {
        sign,
        whole,
        fraction,
    }: MoneyParts,
) -> String {
    sign + &whole + &fraction
}

fn money(amount: f64, currency: &str, sign: Sign) -> MoneyParts {
    let precision = Precision::fixed(currency_style(currency).digits);
    with_currency(standard(amount, 0, precision, sign), currency)
}

pub fn format_money(amount: f64, currency: &str) -> String {
    join(money(amount, currency, PLAIN_SIGN))
}

/// Money split for display: the currency sign, the whole units and the fraction (decimal point
/// included), so a hero figure can step the sign and cents down to muted grey. Joined, the three
/// parts equal [`format_money`].
pub fn format_money_parts(amount: f64, currency: &str) -> MoneyParts {
    money(amount, currency, PLAIN_SIGN)
}

/// Signed money, e.g. +$12.40 / -$3.10.
pub fn format_signed_money(amount: f64, currency: &str) -> String {
    join(money(amount, currency, CHANGE_SIGN))
}

/// Short form for chart axes, e.g. $1.2K. The usual precision is
/// [`COMPACT_FRACTION_DIGITS_DEFAULT`].
pub fn format_compact_money(amount: f64, currency: &str, max_fraction_digits: usize) -> String {
    join(with_currency(
        compact(amount, max_fraction_digits),
        currency,
    ))
}

/// Compact labels for one axis, with only as much precision as it takes to tell them apart.
pub fn format_compact_money_ticks(values: &[f64], currency: &str) -> Vec<String> {
    let mut digits = COMPACT_FRACTION_DIGITS_DEFAULT;
    loop {
        let labels: Vec<String> = values
            .iter()
            .map(|value| format_compact_money(*value, currency, digits))
            .collect();
        let distinct = labels.iter().collect::<HashSet<_>>().len();
        if distinct == labels.len() || digits >= COMPACT_FRACTION_DIGITS_MAX {
            return labels;
        }
        digits += 1;
    }
}

fn plain(value: f64, precision: Precision) -> String {
    let NumberText {
        sign,
        whole,
        fraction,
        ..
    } = standard(value, 0, precision, PLAIN_SIGN);
    format!("{sign}{whole}{fraction}")
}

fn percent(ratio: f64, precision: Precision, sign: Sign) -> String {
    let NumberText {
        sign,
        whole,
        fraction,
        ..
    } = standard(ratio, PERCENT_SHIFT, precision, sign);
    format!("{sign}{whole}{fraction}%")
}

pub fn format_percent_plain(ratio: f64) -> String {
    percent(ratio, PERCENT_PLAIN, PLAIN_SIGN)
}

/// An unsigned chance, precise enough for sub-1% odds, e.g. 0.05%.
pub fn format_chance(ratio: f64) -> String {
    percent(ratio, PERCENT_CHANCE, PLAIN_SIGN)
}

pub fn format_percent(ratio: f64) -> String {
    percent(ratio, PERCENT, CHANGE_SIGN)
}

pub fn format_float(value: f64) -> String {
    plain(value, FLOAT)
}

/// Fraction digits of the shortest decimal that parses back to the same 32-bit float.
fn exact_fraction_digits(value: f64) -> usize {
    if !value.is_finite() || value == 0.0 {
        return FLOAT_FRACTION_DIGITS;
    }
    let exact = Decimal::exact(value);
    // Narrowing to 32 bits is the comparison itself.
    let target = value.abs() as f32;
    for digits in 1..=FLOAT_EXACT_MAX_SIGNIFICANT_DIGITS {
        let candidate = exact.clone().round_significant(digits);
        if candidate.to_f64() as f32 != target {
            continue;
        }
        let significant = i32::try_from(digits).unwrap_or(i32::MAX);
        let needed = usize::try_from(significant - 1 - candidate.exponent()).unwrap_or(0);
        return needed.clamp(FLOAT_FRACTION_DIGITS, FLOAT_EXACT_MAX_FRACTION_DIGITS);
    }
    FLOAT_EXACT_MAX_FRACTION_DIGITS
}

/// The shortest decimal that identifies a 32-bit float, never fewer than the plain float's digits.
pub fn format_float_exact(value: f64) -> String {
    plain(value, Precision::fixed(exact_fraction_digits(value)))
}

pub fn format_integer(value: f64) -> String {
    plain(value, INTEGER)
}

/// "5 minutes ago", "2 hours ago", or "just now" for the last minute.
pub fn format_relative_time(timestamp_ms: i64, now_ms: i64) -> String {
    let elapsed = now_ms.saturating_sub(timestamp_ms).max(0);
    let unit = RELATIVE_UNITS.iter().find(|(_, size)| elapsed >= *size);
    let Some((unit, size)) = unit else {
        return JUST_NOW.to_owned();
    };
    let count = elapsed / size;
    let plural = if count == 1 { "" } else { "s" };
    format!("{} {unit}{plural} ago", format_integer(count as f64))
}

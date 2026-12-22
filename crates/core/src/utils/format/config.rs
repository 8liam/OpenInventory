use super::number::{Precision, Sign};

/// Compact money (chart axes): the usual precision, and the most it grows to.
pub const COMPACT_FRACTION_DIGITS_DEFAULT: usize = 1;
pub const COMPACT_FRACTION_DIGITS_MAX: usize = 6;
/// A 32-bit float needs at most nine significant digits to round-trip.
pub(super) const FLOAT_EXACT_MAX_SIGNIFICANT_DIGITS: usize = 9;
pub(super) const FLOAT_FRACTION_DIGITS: usize = 4;
/// `Intl.NumberFormat` rejected more fraction digits than this.
pub(super) const FLOAT_EXACT_MAX_FRACTION_DIGITS: usize = 20;
pub const EMPTY_VALUE: &str = "—";

/// Anything newer than this reads as "just now".
pub const JUST_NOW_MS: i64 = MINUTE_MS;
pub const JUST_NOW: &str = "just now";
/// How often relative timestamps re-render.
pub const RELATIVE_TIME_REFRESH_MS: u32 = 30_000;

pub(super) const SECOND_MS: i64 = 1_000;
pub(super) const MINUTE_MS: i64 = 60_000;
pub(super) const HOUR_MS: i64 = 3_600_000;
pub(super) const DAY_MS: i64 = 86_400_000;
/// Largest unit first.
pub(super) const RELATIVE_UNITS: [(&str, i64); 3] =
    [("day", DAY_MS), ("hour", HOUR_MS), ("minute", MINUTE_MS)];

pub(super) const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

pub(super) const NO_BREAK_SPACE: char = '\u{a0}';
pub(super) const INFINITY: &str = "∞";
pub(super) const NAN: &str = "NaN";

/// Power of ten each compact suffix stands for, largest first.
pub(super) const COMPACT_SUFFIXES: [(i32, &str); 4] = [(12, "T"), (9, "B"), (6, "M"), (3, "K")];

/// Power of ten between a ratio and its percentage.
pub(super) const PERCENT_SHIFT: i32 = 2;
pub(super) const PERCENT_PLAIN: Precision = Precision { min: 0, max: 1 };
pub(super) const PERCENT_CHANCE: Precision = Precision { min: 1, max: 2 };
pub(super) const PERCENT: Precision = Precision { min: 0, max: 2 };
pub(super) const INTEGER: Precision = Precision::fixed(0);
pub(super) const FLOAT: Precision = Precision::fixed(FLOAT_FRACTION_DIGITS);

pub(super) const PLAIN_SIGN: Sign = Sign::Negative;
pub(super) const CHANGE_SIGN: Sign = Sign::ExceptZero;

const DEFAULT_CURRENCY_DIGITS: usize = 2;

/// How en-US writes a currency. A currency without a symbol is written as its code.
pub(super) struct CurrencyStyle {
    pub symbol: Option<&'static str>,
    pub digits: usize,
}

/// The CLDR data behind every currency in `settings.config.ts` that differs from
/// "code, two digits".
pub(super) fn currency_style(code: &str) -> CurrencyStyle {
    let (symbol, digits) = match code {
        "AUD" => (Some("A$"), 2),
        "BRL" => (Some("R$"), 2),
        "CAD" => (Some("CA$"), 2),
        "CNY" => (Some("CN¥"), 2),
        "EUR" => (Some("€"), 2),
        "GBP" => (Some("£"), 2),
        "HKD" => (Some("HK$"), 2),
        "ILS" => (Some("₪"), 2),
        "INR" => (Some("₹"), 2),
        "JPY" => (Some("¥"), 0),
        "KRW" => (Some("₩"), 0),
        "MXN" => (Some("MX$"), 2),
        "NZD" => (Some("NZ$"), 2),
        "PHP" => (Some("₱"), 2),
        "TWD" => (Some("NT$"), 2),
        "USD" => (Some("$"), 2),
        "VND" => (Some("₫"), 0),
        "CLP" | "COP" | "HUF" | "IDR" | "ISK" => (None, 0),
        "KWD" => (None, 3),
        _ => (None, DEFAULT_CURRENCY_DIGITS),
    };
    CurrencyStyle { symbol, digits }
}

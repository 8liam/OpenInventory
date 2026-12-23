use std::collections::BTreeMap;

use serde::Deserialize;

use super::*;
use crate::test_support::load_golden;

const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
const NOW: i64 = 1_800_000_000_000;

/// Formatted text per column, one entry for each of `values`.
#[derive(Deserialize)]
struct Columns {
    values: Vec<String>,
    formats: BTreeMap<String, Vec<String>>,
}

#[derive(Deserialize)]
struct Ticks {
    currency: String,
    values: Vec<String>,
    labels: Vec<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct FormatGolden {
    money: Columns,
    signed: Columns,
    compact: Columns,
    compact_digits: Columns,
    money_all: Columns,
    signed_all: Columns,
    compact_all: Columns,
    plain: Columns,
    floats: Columns,
    /// Currency, value, sign, whole, fraction.
    parts: Vec<(String, String, String, String, String)>,
    ticks: Vec<Ticks>,
    /// Timestamp, now, text.
    relative: Vec<(i64, i64, String)>,
    /// Timestamp, UTC offset in minutes, date, date and time.
    dates: Vec<(i64, i32, String, String)>,
}

/// Goldens hold numbers as JavaScript prints them, "-0" and "Infinity" included.
fn number(text: &str) -> f64 {
    text.parse().unwrap()
}

fn check(columns: &Columns, format: impl Fn(f64, &str) -> String) {
    assert!(!columns.formats.is_empty());
    for (column, expected) in &columns.formats {
        assert_eq!(expected.len(), columns.values.len());
        for (value, expected) in columns.values.iter().zip(expected) {
            assert_eq!(&format(number(value), column), expected, "{column} {value}");
        }
    }
}

fn plain_format(value: f64, name: &str) -> String {
    match name {
        "percent" => format_percent(value),
        "percentPlain" => format_percent_plain(value),
        "chance" => format_chance(value),
        "integer" => format_integer(value),
        "float" => format_float(value),
        "floatExact" => format_float_exact(value),
        _ => panic!("no Rust formatter for {name}"),
    }
}

fn compact_default(value: f64, currency: &str) -> String {
    format_compact_money(value, currency, COMPACT_FRACTION_DIGITS_DEFAULT)
}

#[test]
fn money_matches_intl() {
    let golden: FormatGolden = load_golden("format");
    check(&golden.money, format_money);
    check(&golden.signed, format_signed_money);
    check(&golden.compact, compact_default);
    check(&golden.compact_digits, |value, digits| {
        format_compact_money(value, "USD", digits.parse().unwrap())
    });
}

#[test]
fn every_currency_matches_intl() {
    let golden: FormatGolden = load_golden("format");
    assert_eq!(golden.money_all.formats.len(), 47);
    check(&golden.money_all, format_money);
    check(&golden.signed_all, format_signed_money);
    check(&golden.compact_all, compact_default);
}

#[test]
fn percentages_integers_and_floats_match_intl() {
    let golden: FormatGolden = load_golden("format");
    check(&golden.plain, plain_format);
    check(&golden.floats, plain_format);
}

#[test]
fn money_parts_match_and_join_back() {
    let golden: FormatGolden = load_golden("format");
    for (currency, value, sign, whole, fraction) in golden.parts {
        let parts = format_money_parts(number(&value), &currency);
        let expected = MoneyParts {
            sign,
            whole,
            fraction,
        };
        assert_eq!(parts, expected, "{currency} {value}");
        let joined = parts.sign + &parts.whole + &parts.fraction;
        assert_eq!(joined, format_money(number(&value), &currency));
    }
}

#[test]
fn axis_ticks_take_only_the_precision_they_need() {
    let golden: FormatGolden = load_golden("format");
    for Ticks {
        currency,
        values,
        labels,
    } in golden.ticks
    {
        let numbers: Vec<f64> = values.iter().map(|value| number(value)).collect();
        assert_eq!(
            format_compact_money_ticks(&numbers, &currency),
            labels,
            "{values:?}"
        );
    }
}

#[test]
fn dates_and_relative_times_match_intl() {
    let golden: FormatGolden = load_golden("format");
    for (timestamp, offset, date, date_time) in golden.dates {
        assert_eq!(format_date(timestamp, offset), date, "{timestamp} {offset}");
        assert_eq!(
            format_date_time(timestamp, offset),
            date_time,
            "{timestamp} {offset}"
        );
    }
    for (timestamp, now, expected) in golden.relative {
        assert_eq!(
            format_relative_time(timestamp, now),
            expected,
            "{}",
            now - timestamp
        );
    }
}

#[test]
fn money_formats_in_the_requested_currency() {
    assert_eq!(format_money(1234.5, "USD"), "$1,234.50");
    assert_eq!(format_money(0.0, "USD"), "$0.00");
    assert_eq!(format_money(10.0, "EUR"), "€10.00");
}

#[test]
fn money_parts_split_sign_whole_units_and_fraction() {
    let parts = format_money_parts(48_213.07, "USD");
    assert_eq!((parts.sign.as_str(), parts.whole.as_str()), ("$", "48,213"));
    assert_eq!(parts.fraction, ".07");
    assert_eq!(format_money_parts(1200.0, "JPY").fraction, "");
}

#[test]
fn compact_money_shortens_large_amounts() {
    assert_eq!(compact_default(1200.0, "USD"), "$1.2K");
    assert_eq!(compact_default(2_500_000.0, "USD"), "$2.5M");
}

#[test]
fn signed_money_carries_its_sign_but_not_for_zero() {
    assert_eq!(format_signed_money(12.4, "USD"), "+$12.40");
    assert_eq!(format_signed_money(-3.1, "USD"), "-$3.10");
    assert_eq!(format_signed_money(0.0, "USD"), "$0.00");
}

#[test]
fn percentages_keep_sub_1_percent_precision_and_sign() {
    assert_eq!(format_percent(0.1234), "+12.34%");
    assert_eq!(format_percent(0.0), "0%");
    assert_eq!(format_chance(0.0005), "0.05%");
}

#[test]
fn floats_use_a_fixed_number_of_digits_and_integers_drop_decimals() {
    assert_eq!(format_float(0.07), "0.0700");
    assert_eq!(format_float_exact(0.07), "0.0700");
    assert_eq!(format_integer(1234.6), "1,235");
}

#[test]
fn exact_floats_keep_adjacent_float32_values_apart() {
    for start in [0.01_f32, 0.07, 0.15, 0.38, 0.45, 0.9999, 0.00123] {
        let next = start.next_up();
        let (a, b) = (
            format_float_exact(start.into()),
            format_float_exact(next.into()),
        );
        assert_ne!(a, b);
        assert_eq!(a.parse::<f64>().unwrap() as f32, start);
        assert_eq!(b.parse::<f64>().unwrap() as f32, next);
    }
    assert_eq!(format_float_exact(0.01_f32.into()), "0.0100");
    assert_eq!(format_float_exact(0.0), "0.0000");
    assert_eq!(format_float_exact(1.0), "1.0000");
}

#[test]
fn relative_time_reads_just_now_under_a_minute_and_never_goes_negative() {
    assert_eq!(format_relative_time(NOW - 30_000, NOW), "just now");
    assert_eq!(
        format_relative_time(NOW + HOUR, NOW),
        "just now",
        "future clock skew"
    );
}

#[test]
fn relative_time_picks_the_largest_fitting_unit_and_floors() {
    assert_eq!(format_relative_time(NOW - 5 * MINUTE, NOW), "5 minutes ago");
    assert_eq!(format_relative_time(NOW - MINUTE, NOW), "1 minute ago");
    assert_eq!(
        format_relative_time(NOW - (2 * HOUR + 59 * MINUTE), NOW),
        "2 hours ago"
    );
    assert_eq!(format_relative_time(NOW - 3 * DAY, NOW), "3 days ago");
}

#[test]
fn a_timestamp_has_a_short_date_and_the_time_to_the_second() {
    let at = 1_700_019_800_000;
    assert_eq!(format_timestamp(at, 0), "11/15/2023, 3:43:20 AM");
    assert_eq!(format_timestamp(at, -300), "11/14/2023, 10:43:20 PM");
    assert_eq!(format_timestamp(at, 330), "11/15/2023, 9:13:20 AM");
    // 2024-01-01, at midnight and at noon.
    let new_year = 1_704_067_200_000;
    assert_eq!(format_timestamp(new_year, 0), "1/1/2024, 12:00:00 AM");
    let noon = new_year + 12 * HOUR + 5 * MINUTE + 7000;
    assert_eq!(format_timestamp(noon, 0), "1/1/2024, 12:05:07 PM");
}

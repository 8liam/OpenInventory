//! `Intl.DateTimeFormat("en-US")` for the two shapes the app shows. The browser knows the zone, so
//! the caller passes the offset in force at that timestamp: minutes east of UTC, which is
//! `-date.getTimezoneOffset()` in JavaScript.

use super::config::{DAY_MS, HOUR_MS, MINUTE_MS, MONTHS};

const HOURS_PER_HALF_DAY: i64 = 12;

struct LocalDate {
    year: i64,
    month: &'static str,
    day: i64,
    hour: i64,
    minute: i64,
}

/// Civil date from days since 1970-01-01 (Howard Hinnant's `civil_from_days`).
fn civil_from_days(days: i64) -> (i64, usize, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    // Months counted from March, so the leap day comes last.
    let march_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * march_month + 2) / 5 + 1;
    let month_index = (march_month + 2) % 12;
    let year = year_of_era + era * 400 + i64::from(month_index < 2);
    (year, usize::try_from(month_index).unwrap_or(0), day)
}

fn local_date(timestamp_ms: i64, utc_offset_minutes: i32) -> LocalDate {
    let local = timestamp_ms.saturating_add(i64::from(utc_offset_minutes) * MINUTE_MS);
    let (year, month_index, day) = civil_from_days(local.div_euclid(DAY_MS));
    let time = local.rem_euclid(DAY_MS);
    LocalDate {
        year,
        month: MONTHS.get(month_index).copied().unwrap_or_default(),
        day,
        hour: time / HOUR_MS,
        minute: time % HOUR_MS / MINUTE_MS,
    }
}

/// "Nov 15, 2023".
pub fn format_date(timestamp_ms: i64, utc_offset_minutes: i32) -> String {
    let LocalDate {
        year, month, day, ..
    } = local_date(timestamp_ms, utc_offset_minutes);
    format!("{month} {day}, {year}")
}

/// "Nov 15, 3:43 AM".
pub fn format_date_time(timestamp_ms: i64, utc_offset_minutes: i32) -> String {
    let LocalDate {
        month,
        day,
        hour,
        minute,
        ..
    } = local_date(timestamp_ms, utc_offset_minutes);
    let period = if hour < HOURS_PER_HALF_DAY {
        "AM"
    } else {
        "PM"
    };
    let hour = match hour % HOURS_PER_HALF_DAY {
        0 => HOURS_PER_HALF_DAY,
        hour => hour,
    };
    format!("{month} {day}, {hour}:{minute:02} {period}")
}

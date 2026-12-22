//! `Intl.DateTimeFormat("en-US")` for the shapes the app shows. The browser knows the zone, so
//! the caller passes the offset in force at that timestamp: minutes east of UTC, which is
//! `-date.getTimezoneOffset()` in JavaScript.

use super::config::{DAY_MS, HOUR_MS, MINUTE_MS, MONTHS, SECOND_MS};

const HOURS_PER_HALF_DAY: i64 = 12;

struct LocalDate {
    year: i64,
    month_index: usize,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
}

impl LocalDate {
    fn month(&self) -> &'static str {
        MONTHS.get(self.month_index).copied().unwrap_or_default()
    }

    /// The hour on a clock face, and its half of the day.
    fn clock_hour(&self) -> (i64, &'static str) {
        let period = if self.hour < HOURS_PER_HALF_DAY {
            "AM"
        } else {
            "PM"
        };
        match self.hour % HOURS_PER_HALF_DAY {
            0 => (HOURS_PER_HALF_DAY, period),
            hour => (hour, period),
        }
    }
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
        month_index,
        day,
        hour: time / HOUR_MS,
        minute: time % HOUR_MS / MINUTE_MS,
        second: time % MINUTE_MS / SECOND_MS,
    }
}

/// "Nov 15, 2023".
pub fn format_date(timestamp_ms: i64, utc_offset_minutes: i32) -> String {
    let date = local_date(timestamp_ms, utc_offset_minutes);
    format!("{} {}, {}", date.month(), date.day, date.year)
}

/// "Nov 15, 3:43 AM".
pub fn format_date_time(timestamp_ms: i64, utc_offset_minutes: i32) -> String {
    let date = local_date(timestamp_ms, utc_offset_minutes);
    let (hour, period) = date.clock_hour();
    let (month, day, minute) = (date.month(), date.day, date.minute);
    format!("{month} {day}, {hour}:{minute:02} {period}")
}

/// "11/15/2023, 3:43:20 AM", as `date.toLocaleString()` writes it.
pub fn format_timestamp(timestamp_ms: i64, utc_offset_minutes: i32) -> String {
    let date = local_date(timestamp_ms, utc_offset_minutes);
    let (hour, period) = date.clock_hour();
    let (month, day, year) = (date.month_index + 1, date.day, date.year);
    let (minute, second) = (date.minute, date.second);
    format!("{month}/{day}/{year}, {hour}:{minute:02}:{second:02} {period}")
}

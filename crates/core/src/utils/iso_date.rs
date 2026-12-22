//! `Date.prototype.toISOString`.

const MS_PER_DAY: i64 = 86_400_000;
const MS_PER_HOUR: i64 = 3_600_000;
const MS_PER_MINUTE: i64 = 60_000;
const MS_PER_SECOND: i64 = 1_000;
/// Farthest a JavaScript `Date` reaches either side of 1970.
const MAX_TIME_MS: i64 = 100_000_000 * MS_PER_DAY;
/// Years outside this range are written with a sign and six digits.
const PLAIN_YEARS: std::ops::RangeInclusive<i64> = 0..=9999;

/// The UTC time as `2026-01-02T03:04:05.678Z`, or `None` beyond what a JavaScript date can hold.
pub fn to_iso_string(epoch_ms: i64) -> Option<String> {
    if !(-MAX_TIME_MS..=MAX_TIME_MS).contains(&epoch_ms) {
        return None;
    }
    let (year, month, day) = civil_date(epoch_ms.div_euclid(MS_PER_DAY));
    let time = epoch_ms.rem_euclid(MS_PER_DAY);
    let year = if PLAIN_YEARS.contains(&year) {
        format!("{year:04}")
    } else {
        format!("{year:+07}")
    };
    Some(format!(
        "{year}-{month:02}-{day:02}T{:02}:{:02}:{:02}.{:03}Z",
        time / MS_PER_HOUR,
        time % MS_PER_HOUR / MS_PER_MINUTE,
        time % MS_PER_MINUTE / MS_PER_SECOND,
        time % MS_PER_SECOND,
    ))
}

/// Year, month and day of a day counted from 1970-01-01, by Howard Hinnant's `civil_from_days`.
/// It counts in 400-year eras of years that start in March, which puts leap days last.
fn civil_date(days: i64) -> (i64, i64, i64) {
    const DAYS_PER_ERA: i64 = 146_097;
    const DAYS_FROM_YEAR_ZERO: i64 = 719_468;
    let days = days + DAYS_FROM_YEAR_ZERO;
    let era = days.div_euclid(DAYS_PER_ERA);
    let day_of_era = days.rem_euclid(DAYS_PER_ERA);
    let year_of_era =
        (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dates_read_as_javascript_writes_them() {
        for (ms, text) in [
            (0, "1970-01-01T00:00:00.000Z"),
            (-1, "1969-12-31T23:59:59.999Z"),
            (951_782_400_000, "2000-02-29T00:00:00.000Z"),
            (1_709_251_199_999, "2024-02-29T23:59:59.999Z"),
            (-62_198_755_200_000, "-000001-01-01T00:00:00.000Z"),
            (253_402_300_800_000, "+010000-01-01T00:00:00.000Z"),
            (MAX_TIME_MS, "+275760-09-13T00:00:00.000Z"),
        ] {
            assert_eq!(to_iso_string(ms).as_deref(), Some(text));
        }
        assert_eq!(to_iso_string(MAX_TIME_MS + 1), None);
    }
}

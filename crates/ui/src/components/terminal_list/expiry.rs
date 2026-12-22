use oi_core::copy::terminal::{EXPIRED, EXPIRES_IN, EXPIRES_SOON};

const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 24 * HOUR_MS;

/// "Expires in 2d 3h (Nov 15, 3:43 AM)". `format_time` writes the moment in the user's zone.
pub fn expiry_text(expires_at: i64, now: i64, format_time: impl Fn(i64) -> String) -> String {
    let remaining = expires_at - now;
    if remaining <= 0 {
        return EXPIRED.to_owned();
    }
    let days = remaining / DAY_MS;
    let hours = remaining % DAY_MS / HOUR_MS;
    let span = match (days, hours) {
        (0, 0) => EXPIRES_SOON.to_owned(),
        (0, hours) => format!("{hours}h"),
        (days, hours) => format!("{days}d {hours}h"),
    };
    format!("{EXPIRES_IN} {span} ({})", format_time(expires_at))
}

#[cfg(test)]
mod tests {
    use super::expiry_text;

    const HOUR: i64 = 3_600_000;

    fn left(remaining: i64) -> String {
        expiry_text(remaining + 5, 5, |at| at.to_string())
    }

    #[test]
    fn counts_down_in_days_and_hours() {
        assert_eq!(left(75 * HOUR), "Expires in 3d 3h (270000005)");
        assert_eq!(left(48 * HOUR), "Expires in 2d 0h (172800005)");
        assert_eq!(left(24 * HOUR - 1), "Expires in 23h (86400004)");
        assert_eq!(left(HOUR - 1), "Expires in less than 1 hour (3600004)");
    }

    #[test]
    fn says_so_once_it_has_expired() {
        assert_eq!(left(0), "Expired");
        assert_eq!(left(-HOUR), "Expired");
    }
}

use std::time::Duration;

pub(super) const GATEWAY_FILE: &str = "gateway.json";
pub(super) const SCENARIOS_FILE: &str = "scenarios.json";

/// An activated Terminal runs for this long from the clock the fixture was given.
pub(super) const ACTIVATED_FOR: Duration = Duration::from_hours(7 * 24);

/// Every snapshot starts here, before anything has changed.
pub(super) const FIRST_REVISION: u64 = 1;

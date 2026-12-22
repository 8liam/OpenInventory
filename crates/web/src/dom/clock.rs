use js_sys::Date;
use oi_core::utils::format::{format_date, format_date_time};
use wasm_bindgen::JsValue;

/// Milliseconds since 1970, as `Date.now()`.
#[expect(
    clippy::cast_possible_truncation,
    reason = "a clock reading fits i64 for ages"
)]
pub fn now_ms() -> i64 {
    Date::now() as i64
}

/// Minutes east of UTC in the user's zone, at that moment.
#[expect(clippy::cast_precision_loss, reason = "timestamps are far below 2^53")]
#[expect(
    clippy::cast_possible_truncation,
    reason = "whole minutes, below a day"
)]
fn utc_offset_minutes(timestamp_ms: i64) -> i32 {
    let date = Date::new(&JsValue::from_f64(timestamp_ms as f64));
    -date.get_timezone_offset() as i32
}

/// `new Date(timestamp).toLocaleString()`: the browser's own idea of a date and time.
#[expect(clippy::cast_precision_loss, reason = "timestamps are far below 2^53")]
pub fn browser_date_time(timestamp_ms: i64) -> String {
    let date = Date::new(&JsValue::from_f64(timestamp_ms as f64));
    // The method of `Object`, whose binding passes no locale and so takes the browser's.
    js_sys::Object::to_locale_string(&date).into()
}

/// "Nov 15, 2023" in the user's zone.
pub fn local_date(timestamp_ms: i64) -> String {
    format_date(timestamp_ms, utc_offset_minutes(timestamp_ms))
}

/// "Nov 15, 3:43 AM" in the user's zone.
pub fn local_date_time(timestamp_ms: i64) -> String {
    format_date_time(timestamp_ms, utc_offset_minutes(timestamp_ms))
}

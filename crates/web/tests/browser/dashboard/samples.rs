//! The data of `tools/goldens/dashboard.cases.tsx`.

use oi_core::items::dashboard_types::{Dashboard, HistoryPoint, Slice};
use std::collections::HashMap;

const DATA: &str = include_str!("../../../tools/goldens/data/dashboard.json");
const DAY_MS: i64 = 86_400_000;

/// `full`, `partial` or `empty`.
pub fn dashboard(name: &str) -> Dashboard {
    let mut all: HashMap<String, Dashboard> = serde_json::from_str(DATA).unwrap();
    all.remove(name).unwrap()
}

/// Points a day apart, the last one at `end_at`.
pub fn history(count: u32, end_at: i64) -> Vec<HistoryPoint> {
    let point = |index: u32| HistoryPoint {
        taken_at: end_at - i64::from(count - 1 - index) * DAY_MS,
        total_value: f64::from(100 + index * 10),
        inventory_value: f64::from(60 + index * 5),
        storage_value: f64::from(40 + index * 5),
    };
    (0..count).map(point).collect()
}

pub fn slice(label: &str, value: f64, count: u32) -> Slice {
    Slice {
        label: label.to_owned(),
        value,
        count,
        color: None,
    }
}

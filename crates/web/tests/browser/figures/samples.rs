//! The data of `tools/goldens/figures.cases.tsx`.

use oi_core::cases::types::MonthCount;
use oi_core::items::dashboard_types::{Slice, ValueChange};
use oi_web::components::value_chart::ChartPoint;
use web_sys::js_sys::Date;

const HOUR_MS: i64 = 3_600_000;

pub fn slice(label: &str, value: f64, count: u32, color: Option<&str>) -> Slice {
    Slice {
        label: label.to_owned(),
        value,
        count,
        color: color.map(str::to_owned),
    }
}

pub fn slices() -> Vec<Slice> {
    vec![
        slice("Rifles", 71.5, 1300, Some("#111111")),
        slice("Pistols", 20.25, 1, Some("var(--chart-2)")),
        slice("Knives", 8.25, 4, Some("")),
    ]
}

pub fn plain_slices() -> Vec<Slice> {
    let plain = |slice| Slice {
        color: None,
        ..slice
    };
    slices().into_iter().map(plain).collect()
}

pub fn change(day: Option<f64>, week: Option<f64>, month: Option<f64>) -> ValueChange {
    ValueChange { day, week, month }
}

/// Points from noon on 5 January 2026, local time, so labels don't depend on the zone.
pub fn points(step_hours: i64, values: &[f64]) -> Vec<ChartPoint> {
    let start = Date::new_with_year_month_day_hr(2026, 0, 5, 12).get_time() as i64;
    (0..)
        .zip(values)
        .map(|(index, &value)| ChartPoint {
            taken_at: start + index * step_hours * HOUR_MS,
            value,
        })
        .collect()
}

pub fn daily() -> Vec<ChartPoint> {
    points(24, &[100.0, 120.5, 90.0, 90.0, 1310.25, 1200.0])
}

pub fn months(count: u32) -> Vec<MonthCount> {
    (0..count)
        .map(|index| MonthCount {
            month: format!("{}-{:02}", 2020 + index / 12, index % 12 + 1),
            count: index * 700,
        })
        .collect()
}

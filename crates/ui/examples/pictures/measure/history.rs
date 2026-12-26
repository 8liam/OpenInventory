//! How long the dashboard takes to draw and to follow the pointer when its value history is long.
//! The app stores a value an hour for two years.

use super::{STEP, WINDOW, report, timed, times};
use crate::harness::{Screen, Start};
use crate::studio::Studio;
use gpui::{Modifiers, Pixels, ScrollDelta, ScrollEvent, point, px};
use oi_core::items::dashboard_types::{Dashboard, HistoryPoint};
use oi_core::storage::config::storage_api;
use oi_server::fixture::CLOCK_MS;

const HOUR_MS: i64 = 3_600_000;
/// Three months, a year and two years of hours.
const HOURS: [u32; 3] = [2160, 8760, 17_520];
/// Where the pointer goes next, in the chart. Wider than the space between two points.
const POINTER_STEP: f32 = 7.0;

/// From the row of buttons to the chart.
const CHART_BELOW: Pixels = px(120.0);

/// Prices move at random, by up to this part of the value an hour. It is the same walk every time.
const HOURLY_MOVE: f64 = 0.004;
const START_VALUE: f64 = 200_000.0;

fn random_walk(hours: u32) -> Vec<HistoryPoint> {
    let mut random = 1_u32;
    let mut total = START_VALUE;
    (0..hours)
        .map(|hour| {
            random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let share = f64::from(random) / f64::from(u32::MAX) - 0.5;
            total *= 1.0 + 2.0 * HOURLY_MOVE * share;
            HistoryPoint {
                taken_at: CLOCK_MS - i64::from(hours - hour) * HOUR_MS,
                total_value: total,
                inventory_value: total * 0.8,
                storage_value: total * 0.2,
            }
        })
        .collect()
}

pub fn run(studio: &Studio) {
    println!("| Dashboard | Points | Median ms | Longest ms |\n| --- | ---: | ---: | ---: |");
    for hours in HOURS {
        let mut cx = studio.context();
        let start = Start {
            window: WINDOW,
            ..Start::default()
        };
        let mut screen = Screen::waiting(&start, &mut cx);
        let state = screen.settled_state();
        screen.show(&state);
        let asked = screen.host.asked_for(storage_api::DASHBOARD);
        let mut dashboard: Dashboard = screen.host.fetch(asked.last().unwrap());
        dashboard.history = random_walk(hours);
        let body = serde_json::to_string(&dashboard).unwrap();
        drop(screen);

        let mut cx = studio.context();
        let mut screen = Screen::waiting(&start, &mut cx);
        screen.host.replace(storage_api::DASHBOARD, body);
        screen.show(&state);
        let count = usize::try_from(hours).unwrap();
        let frame = times(|| timed(|| screen.cx.update(|window, _| window.refresh())));
        report("A frame", count, &frame);
        let mut direction = -1.0;
        let scrolled = times(|| {
            direction = -direction;
            timed(|| {
                screen.cx.simulate_event(ScrollEvent {
                    position: point(px(700.0), px(450.0)),
                    delta: ScrollDelta::Pixels(point(px(0.0), px(direction * -STEP))),
                    ..ScrollEvent::default()
                });
            })
        });
        report("A scroll step and its frame", count, &scrolled);
        // Below the names of the series, which is where the chart is.
        let axis = screen.at("CSV").center().y + CHART_BELOW;
        let mut x = 500.0;
        let hovered = times(|| {
            x += POINTER_STEP;
            timed(|| {
                let place = point(px(x), axis);
                screen
                    .cx
                    .simulate_mouse_move(place, None, Modifiers::none());
            })
        });
        report("The pointer moves over the chart", count, &hovered);
    }
    println!();
}

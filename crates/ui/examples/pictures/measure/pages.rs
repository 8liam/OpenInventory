//! How long the pages keep the user waiting, on the fixture's hundred items.
//!
//! The server and the pictures are not counted: the app has those worked out in the background, and
//! only a test waits for them on the spot.

use super::{Times, WINDOW};
use crate::harness::{Screen, Start};
use crate::studio::Studio;
use oi_ui::state::Route;
use std::time::{Duration, Instant};

/// Each run starts the app anew, because the second time everything is there already.
const RUNS: usize = 7;
const QUERY: [&str; 7] = ["r", "e", "d", "l", "i", "n", "e"];

struct Stopwatch {
    screen: Screen,
    laps: Vec<(String, Duration)>,
}

impl Stopwatch {
    fn time(&mut self, what: impl Into<String>, act: impl FnOnce(&mut Screen)) {
        let (start, waited) = (Instant::now(), self.screen.host.waited());
        act(&mut self.screen);
        let waited = self.screen.host.waited() - waited;
        let lap = start.elapsed().saturating_sub(waited);
        self.laps.push((what.into(), lap));
    }
}

fn walk(studio: &Studio) -> Vec<(String, Duration)> {
    let mut cx = studio.context();
    let start = Start {
        window: WINDOW,
        ..Start::default()
    };
    let screen = Screen::waiting(&start, &mut cx);
    let state = screen.settled_state();
    let mut watch = Stopwatch {
        screen,
        laps: Vec::new(),
    };
    // Opening a page is two or three frames here, and one where nothing changes.
    watch.time("Dashboard: opens", |screen| screen.show(&state));
    watch.time("Dashboard: two frames", |screen| screen.settle());
    watch.time("Items: opens", |screen| screen.open_page(Route::Items));
    watch.time("Items: two frames", |screen| screen.settle());
    watch.screen.click("Search items");
    for (index, letter) in QUERY.into_iter().enumerate() {
        let what = format!("Items: key {} of a search", index + 1);
        watch.time(what, |screen| screen.cx.simulate_input(letter));
    }
    watch.time("Storage: opens", |screen| screen.open_page(Route::Storage));
    watch.time("Storage: a unit with 999 items opens", |screen| {
        screen.click("Nearly full");
    });
    watch.time("Storage: as cards", |screen| screen.click("Grid"));
    watch.laps
}

pub fn run(studio: &Studio) {
    println!("| Step | Median ms | Longest ms |\n| --- | ---: | ---: |");
    let runs: Vec<_> = (0..RUNS).map(|_| walk(studio)).collect();
    for (index, (what, _)) in runs[0].iter().enumerate() {
        let mut laps: Vec<_> = runs.iter().map(|laps| laps[index].1).collect();
        laps.sort();
        let times = Times {
            middle: laps[RUNS / 2],
            longest: laps[RUNS - 1],
        };
        let milliseconds = |time: Duration| time.as_secs_f64() * 1000.0;
        println!(
            "| {what} | {:.2} | {:.2} |",
            milliseconds(times.middle),
            milliseconds(times.longest)
        );
    }
    println!();
}

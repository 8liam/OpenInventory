//! How long the work behind long lists takes, with the platform's own text.

mod history;
mod pages;

use crate::harness::Stage;
use crate::harness::lists::{Lists, look, numbered};
use crate::studio::Studio;
use gpui::{ScrollDelta, ScrollEvent, point, px};
use oi_core::items::item_sort_config::{ItemSortField, SortDirection};
use oi_core::items::listed_item::ListedItem;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::settings::config::DEFAULT_FLOAT_THRESHOLD;
use oi_core::theme::ResolvedScheme;
use oi_ui::components::data_table::Sorter;
use oi_ui::components::item_collection::ItemFilter;
use oi_ui::components::item_sort::item_sort_value;
use std::sync::Arc;
use std::time::{Duration, Instant};

const COUNTS: [usize; 2] = [5000, 20_000];
const RUNS: usize = 25;
const WINDOW: (f32, f32) = (1440.0, 900.0);
/// Less than a row, more than a wheel's step.
const STEP: f32 = 48.0;

/// The middle one and the longest of several runs.
struct Times {
    middle: Duration,
    longest: Duration,
}

fn times(mut run: impl FnMut() -> Duration) -> Times {
    let mut times: Vec<_> = (0..RUNS).map(|_| run()).collect();
    times.sort();
    Times {
        middle: times[RUNS / 2],
        longest: times[RUNS - 1],
    }
}

fn timed<T>(work: impl FnOnce() -> T) -> Duration {
    let start = Instant::now();
    let result = work();
    let time = start.elapsed();
    drop(result);
    time
}

fn report(what: &str, count: usize, times: &Times) {
    let milliseconds = |time: Duration| time.as_secs_f64() * 1000.0;
    let (middle, longest) = (milliseconds(times.middle), milliseconds(times.longest));
    println!("| {what} | {count} | {middle:.2} | {longest:.2} |");
}

pub fn run(studio: &Studio) {
    pages::run(studio);
    history::run(studio);
    println!("| Work | Items | Median ms | Longest ms |\n| --- | ---: | ---: | ---: |");
    for count in COUNTS {
        // Names in no order, so that sorting them is work.
        let mut items = numbered(count);
        items.sort_by_key(|item| item.id.chars().rev().collect::<String>());
        sorts(&items);
        filters(&items);
        for (view, name) in [(ItemViewMode::List, "Table"), (ItemViewMode::Grid, "Grid")] {
            frames(studio, &items, view, name);
        }
    }
}

fn sorts(items: &[Arc<ListedItem>]) {
    let sort = |sorter: &mut Sorter<ListedItem>, items: &[Arc<ListedItem>], field| {
        sorter.sort(
            items,
            |item| item_sort_value(item, field, DEFAULT_FLOAT_THRESHOLD),
            SortDirection::Desc,
        )
    };
    for (field, name) in [
        (ItemSortField::Price, "Sort by price"),
        (ItemSortField::Item, "Sort by name"),
    ] {
        let times = times(|| timed(|| sort(&mut Sorter::default(), items, field)));
        report(name, items.len(), &times);
    }
    let mut sorter = Sorter::default();
    sort(&mut sorter, items, ItemSortField::Item);
    let half: Vec<_> = items.iter().step_by(2).cloned().collect();
    let times = times(|| timed(|| sort(&mut sorter, &half, ItemSortField::Item)));
    report(
        "Order a filtered half by remembered ranks",
        items.len(),
        &times,
    );
}

fn filters(items: &[Arc<ListedItem>]) {
    let texts = look().account_texts;
    let filter = ItemFilter {
        query: "skin 01".to_owned(),
        ..ItemFilter::default()
    };
    let apply = |items: &[_]| timed(|| filter.apply(items, &texts, DEFAULT_FLOAT_THRESHOLD));
    let first = times(|| apply(&numbered(items.len())));
    report(
        "First search, which prepares the texts",
        items.len(),
        &first,
    );
    apply(items);
    report("Search", items.len(), &times(|| apply(items)));
}

fn frames(studio: &Studio, items: &[Arc<ListedItem>], view: ItemViewMode, name: &str) {
    let mut cx = studio.context();
    let shown = items.to_vec();
    let mut stage = Stage::new(WINDOW, ResolvedScheme::Light, &mut cx, move |_, cx| {
        Lists::new(&shown, view, cx)
    });
    // Every change to the app draws the window again before the call returns.
    let still = times(|| timed(|| stage.cx.update(|window, _| window.refresh())));
    report(&format!("{name}: a frame"), items.len(), &still);
    let scrolled = times(|| {
        timed(|| {
            stage.cx.simulate_event(ScrollEvent {
                position: point(px(700.0), px(450.0)),
                delta: ScrollDelta::Pixels(point(px(0.0), px(-STEP))),
                ..ScrollEvent::default()
            });
        })
    });
    report(
        &format!("{name}: a scroll step and its frame"),
        items.len(),
        &scrolled,
    );
    let collection = stage.update(|lists, _, _| lists.collection.clone());
    let mut is_narrowed = false;
    let filtered = times(|| {
        is_narrowed = !is_narrowed;
        let filter = ItemFilter {
            query: if is_narrowed { "skin 01" } else { "" }.to_owned(),
            ..ItemFilter::default()
        };
        timed(|| {
            stage.cx.update(|_, cx| {
                collection.update(cx, |collection, cx| collection.set_filter(filter, cx));
            });
        })
    });
    report(
        &format!("{name}: a new search and its frame"),
        items.len(),
        &filtered,
    );
}

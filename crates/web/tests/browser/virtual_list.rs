//! Rows of unknown height: measured once drawn, without moving what the user looks at.

use crate::support::{Mounted, all, find, fire, mount, sleep, until};
use leptos::html::Div;
use leptos::prelude::*;
use leptos::tachys::view::Mountable;
use oi_web::view::keyed;
use oi_web::virtual_list::{Spacing, Virtualizer, use_virtualizer};
use std::time::Duration;
use wasm_bindgen_test::wasm_bindgen_test;

const COUNT: usize = 100;
const ESTIMATE: f64 = 50.0;
const ACTUAL: f64 = 80.0;
const SPACING: Spacing = Spacing {
    gap: 10.0,
    padding_start: 16.0,
    padding_end: 16.0,
    overscan: 2,
};
/// Long enough for a resize observer to report.
const LAID_OUT: Duration = Duration::from_millis(150);

#[component]
fn List(control: StoredValue<Option<Virtualizer>>) -> impl IntoView {
    let scroller = NodeRef::<Div>::new();
    let list = use_virtualizer(
        scroller,
        Signal::stored(COUNT),
        Signal::stored(ESTIMATE),
        SPACING,
    );
    control.set_value(Some(list));
    let window = Signal::derive(move || list.window().collect::<Vec<_>>());
    let row = move |index: Signal<usize>| {
        let element = NodeRef::<Div>::new();
        list.measure_row(element, index);
        view! {
            <div
                node_ref=element
                class="row"
                data-index=move || index.get()
                style:position="absolute"
                style:height=format!("{ACTUAL}px")
                style:transform=move || format!("translateY({}px)", list.start(index.get()))
            ></div>
        }
    };
    view! {
        <div node_ref=scroller class="list" style="height: 300px; width: 200px; overflow: auto">
            <div style:height=move || format!("{}px", list.total_size()) style:position="relative">
                {keyed(window, |_, index| *index, row)}
            </div>
        </div>
    }
}

fn rows<M: Mountable>(host: &Mounted<M>) -> Vec<(usize, f64)> {
    let top = find(host, ".list").get_bounding_client_rect().top();
    all(host, ".row")
        .iter()
        .map(|row| {
            let index = row.get_attribute("data-index").unwrap().parse().unwrap();
            (index, row.get_bounding_client_rect().top() - top)
        })
        .collect()
}

#[wasm_bindgen_test]
async fn rows_are_placed_by_their_measured_height() {
    let control = StoredValue::new(None);
    let host = mount(move || view! { <List control=control /> }).await;
    sleep(LAID_OUT).await;
    let placed = rows(&host);
    assert_eq!(placed[0], (0, 16.0));
    for pair in placed.windows(2) {
        assert_eq!(pair[1], (pair[0].0 + 1, pair[0].1 + ACTUAL + SPACING.gap));
    }
}

#[wasm_bindgen_test]
async fn scrolling_to_an_unmeasured_row_ends_with_it_in_view() {
    let control = StoredValue::new(None::<Virtualizer>);
    let host = mount(move || view! { <List control=control /> }).await;
    let list = control.get_value().unwrap();
    for index in [60, COUNT - 1, 20, 0] {
        list.scroll_to(index);
        let in_view = || {
            let row = rows(&host).into_iter().find(|row| row.0 == index);
            row.is_some_and(|(_, top)| top >= -0.5 && top + ACTUAL <= 300.5)
        };
        sleep(LAID_OUT).await;
        until(in_view).await;
    }
}

#[wasm_bindgen_test]
async fn measuring_a_row_above_the_view_does_not_move_the_view() {
    let control = StoredValue::new(None::<Virtualizer>);
    let host = mount(move || view! { <List control=control /> }).await;
    sleep(LAID_OUT).await;
    let scroller = find(&host, ".list");
    // Far enough for rows above the top edge that have never been measured.
    scroller.set_scroll_top(3_000);
    fire(&scroller, "scroll").await;
    let first = rows(&host).into_iter().find(|row| row.1 > 0.0).unwrap();
    sleep(LAID_OUT).await;
    let now = rows(&host)
        .into_iter()
        .find(|row| row.0 == first.0)
        .unwrap();
    assert!(
        (now.1 - first.1).abs() <= 1.0,
        "moved from {} to {}",
        first.1,
        now.1
    );
    assert!(scroller.scroll_top() > 3_000);
}

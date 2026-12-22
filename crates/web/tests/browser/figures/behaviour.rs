//! The behaviour tests beside the React components, ported where the recorded DOM does not
//! already say it.

use super::samples::{daily, slice, slices};
use crate::support::{
    all, button, click, find, fire, hover, hover_at, mount, settle, shows_text, sleep, until,
};
use leptos::prelude::*;
use oi_core::items::view_mode::ItemViewMode;
use oi_web::components::bar_list::BarList;
use oi_web::components::donut_chart::DonutChart;
use oi_web::components::value_chart::ValueChart;
use oi_web::components::view_toggle::ViewToggle;
use std::time::Duration;
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
async fn choosing_a_view_reports_it() {
    let mode = RwSignal::new(ItemViewMode::Grid);
    let host =
        mount(move || view! { <ViewToggle value=mode on_change=move |id| mode.set(id) /> }).await;
    let list = button(&host, "List");
    click(&list).await;
    assert_eq!(mode.get_untracked(), ItemViewMode::List);
    assert_eq!(list.get_attribute("aria-pressed").as_deref(), Some("true"));
}

#[wasm_bindgen_test]
async fn a_bar_reports_hover_and_focus() {
    let active = RwSignal::new(None::<String>);
    let host = mount(move || {
        view! {
            <BarList
                slices=slices()
                currency="USD"
                active_label=active
                on_active_change=move |label| active.set(label)
            />
        }
    })
    .await;
    let rows = all(&host, "li");
    hover(&rows[1], true).await;
    assert_eq!(active.get_untracked().as_deref(), Some("Pistols"));
    assert!(rows[0].class_name().contains("opacity-60"));
    assert!(!rows[1].class_name().contains("opacity-60"));
    hover(&rows[1], false).await;
    assert_eq!(active.get_untracked(), None);
    rows[2].focus().unwrap();
    assert_eq!(active.get_untracked().as_deref(), Some("Knives"));
}

#[wasm_bindgen_test]
async fn new_values_keep_the_rows_and_their_focus() {
    let data = RwSignal::new(slices());
    let host = mount(move || {
        view! {
            <BarList slices=data currency="USD" on_active_change=|_| () />
        }
    })
    .await;
    let rows = all(&host, "li");
    rows[1].focus().unwrap();
    data.set(vec![
        slice("Rifles", 10.0, 1, None),
        slice("Pistols", 30.0, 2, None),
        slice("Smgs", 5.0, 2, None),
    ]);
    settle().await;
    let now = all(&host, "li");
    assert_eq!(now[..2], rows[..2]);
    assert_ne!(now[2], rows[2]);
    assert_eq!(crate::support::focused().as_ref(), Some(&rows[1]));
    assert!(shows_text(&now[1], "$30.00"));
    assert!(shows_text(&now[2], "Smgs"));
}

#[wasm_bindgen_test]
async fn a_donut_reports_the_slice_under_the_pointer_and_its_own_hover_wins() {
    let reported = RwSignal::new(None::<String>);
    let host = mount(move || {
        view! {
            <DonutChart
                slices=slices()
                currency="USD"
                total_label="Total"
                active_label="Knives"
                on_active_change=move |label| reported.set(label)
            />
        }
    })
    .await;
    assert!(shows_text(&find(&host, ".donut-readout"), "Knives"));
    let first = host.query_selector("circle").unwrap().unwrap();
    hover(&first, true).await;
    assert_eq!(reported.get_untracked().as_deref(), Some("Rifles"));
    let readout = find(&host, ".donut-readout");
    assert!(shows_text(&readout, "Rifles"));
    assert!(shows_text(&readout, "71.5%"));
    hover(&first, false).await;
    assert_eq!(reported.get_untracked(), None);
}

#[wasm_bindgen_test]
async fn a_chart_reads_out_the_nearest_point_and_forgets_it_on_leaving() {
    let host = mount(|| {
        view! {
            <div style="width: 600px">
                <ValueChart points=daily() currency="USD" />
            </div>
        }
    })
    .await;
    until(|| host.query_selector("svg").unwrap().is_some()).await;
    let chart = host.query_selector("svg").unwrap().unwrap();
    assert_eq!(chart.get_attribute("width").as_deref(), Some("600"));
    hover_at(&chart, 0.0).await;
    assert!(shows_text(&host, "$100.00"));
    hover_at(&chart, 599.0).await;
    assert!(shows_text(&host, "$1,200.00"));
    fire(&chart, "pointerleave").await;
    assert!(!shows_text(&host, "$1,200.00"));
}

#[wasm_bindgen_test]
async fn a_chart_follows_its_width() {
    let width = RwSignal::new(600);
    let host = mount(move || {
        view! {
            <div style:width=move || format!("{}px", width.get())>
                <ValueChart points=daily() currency="USD" />
            </div>
        }
    })
    .await;
    let drawn = |wide: &str| {
        let chart = host.query_selector("svg").unwrap();
        chart.is_some_and(|chart| chart.get_attribute("width").as_deref() == Some(wide))
    };
    until(|| drawn("600")).await;
    width.set(320);
    until(|| drawn("320")).await;
    sleep(Duration::ZERO).await;
    assert_eq!(all(&host, "div").len(), 2);
}

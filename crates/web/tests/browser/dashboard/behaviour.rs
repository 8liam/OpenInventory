//! The behaviour tests beside the React components, ported where the recorded DOM does not
//! already say it.

use super::samples::{dashboard, shared};
use crate::support::fixtures::{history, slice};
use crate::support::{
    all, button, click, download, exists, find, hover, mount, mount_at, named, settle, shows_text,
    until,
};
use leptos::prelude::*;
use oi_core::items::dashboard_types::HistoryPoint;
use oi_web::components::breakdown_panel::BreakdownPanel;
use oi_web::components::history_panel::HistoryPanel;
use oi_web::components::insights::Insights;
use oi_web::components::portfolio_hero::PortfolioHero;
use oi_web::dom::{local_year_start, now_ms, today_iso};
use std::sync::Arc;
use wasm_bindgen::JsCast;
use wasm_bindgen_test::wasm_bindgen_test;
use web_sys::js_sys::Date;
use web_sys::{Element, HtmlElement};

const DAY_MS: i64 = 86_400_000;

fn pressed(pill: &HtmlElement) -> bool {
    pill.get_attribute("aria-pressed").as_deref() == Some("true")
}

fn disabled(control: &HtmlElement) -> bool {
    control.has_attribute("disabled")
}

#[wasm_bindgen_test]
async fn another_tab_swaps_the_rows_and_drops_the_highlight() {
    let host = mount(|| {
        view! { <BreakdownPanel dashboard=shared("full") currency="USD" /> }
    })
    .await;
    let rarity = named(&host, "[role=tab]", "Rarity");
    assert_eq!(all(&host, "[role=tab]").len(), 4);
    hover(&all(&host, "li")[0], true).await;
    assert!(shows_text(&find(&host, ".donut-readout"), "Rifle"));
    click(&rarity).await;
    assert_eq!(
        rarity.get_attribute("aria-selected").as_deref(),
        Some("true")
    );
    let list = find(&host, "ul");
    assert!(shows_text(&list, "Covert"));
    assert!(!shows_text(&list, "Rifle"));
    assert!(!exists(&host, ".donut-readout"));
    assert!(!exists(&host, "li.opacity-60"));
}

#[wasm_bindgen_test]
async fn a_row_and_its_slice_highlight_each_other() {
    let host = mount(|| {
        view! { <BreakdownPanel dashboard=shared("full") currency="USD" /> }
    })
    .await;
    let circles = host.query_selector_all("circle").unwrap();
    let knife: Element = circles.get(1).unwrap().unchecked_into();
    hover(&knife, true).await;
    let rows = all(&host, "li");
    assert!(!rows[1].class_name().contains("opacity-60"));
    assert_eq!(all(&host, "li.opacity-60").len(), rows.len() - 1);
}

#[wasm_bindgen_test]
async fn new_numbers_keep_the_chosen_tab() {
    let data = RwSignal::new(shared("full"));
    let host = mount(move || view! { <BreakdownPanel dashboard=data currency="USD" /> }).await;
    click(&button(&host, "Location")).await;
    data.update(|data| Arc::make_mut(data).by_location[0].slice.label = "Moved".to_owned());
    settle().await;
    assert!(shows_text(&find(&host, "ul"), "Moved"));
}

#[wasm_bindgen_test]
async fn a_tail_of_tiny_slices_folds_into_other() {
    let mut data = dashboard("empty");
    data.by_category = (0..11)
        .map(|index| slice(&format!("Type {index}"), 10.0 - f64::from(index) * 0.1, 1))
        .collect();
    let data = Arc::new(data);
    let host = mount(move || view! { <BreakdownPanel dashboard=data currency="USD" /> }).await;
    let rows = all(&host, "li");
    assert_eq!(rows.len(), 9);
    assert!(shows_text(&rows[8], "Other"));
    assert!(shows_text(&rows[8], "$27.30"));
}

#[wasm_bindgen_test]
async fn series_and_range_pills_choose_what_is_drawn() {
    let host = mount(|| {
        view! {
            <div style="width: 600px">
                <HistoryPanel history=dashboard("full").history currency="USD" />
            </div>
        }
    })
    .await;
    until(|| exists(&host, "svg[role=img]")).await;
    let line = || {
        let path = host
            .query_selector("svg[role=img] path[fill=none]")
            .unwrap();
        path.unwrap().get_attribute("d").unwrap()
    };
    let total_line = line();
    let (total, inventory) = (button(&host, "Total"), button(&host, "Inventory"));
    assert!(pressed(&total));
    click(&inventory).await;
    assert!(pressed(&inventory));
    assert!(!pressed(&total));
    let inventory_line = line();
    assert_ne!(inventory_line, total_line);
    click(&button(&host, "1W")).await;
    assert!(!pressed(&button(&host, "All time")));
    assert!(line().len() < inventory_line.len());
}

#[wasm_bindgen_test]
async fn a_range_with_too_few_points_is_disabled() {
    let sparse: Vec<HistoryPoint> = history(2)
        .into_iter()
        .zip([400 * DAY_MS, 0])
        .map(|(point, age)| HistoryPoint {
            taken_at: now_ms() - age,
            ..point
        })
        .collect();
    let dense = history(5);
    let daily = mount(move || view! { <HistoryPanel history=dense currency="USD" /> }).await;
    // Points are a day apart, so 1D holds two and 1W holds five: both selectable.
    for range in ["1D", "1W", "All time"] {
        assert!(!disabled(&button(&daily, range)), "{range}");
    }
    let sparse = mount(move || view! { <HistoryPanel history=sparse currency="USD" /> }).await;
    assert!(disabled(&button(&sparse, "1D")));
    assert!(!disabled(&button(&sparse, "All time")));
}

#[wasm_bindgen_test]
fn a_year_starts_at_local_midnight_on_the_first_of_january() {
    let noon = Date::new_with_year_month_day_hr(2026, 5, 15, 12).get_time() as i64;
    let start = Date::new_with_year_month_day(2026, 0, 1).get_time() as i64;
    assert_eq!(local_year_start(noon), start);
    assert_eq!(local_year_start(start), start);
    assert_ne!(local_year_start(start - 1), start);
}

#[wasm_bindgen_test]
async fn the_history_downloads_as_csv_and_json() {
    let points = dashboard("full").history;
    let first = points[0].taken_at;
    let host = mount(move || view! { <HistoryPanel history=points currency="EUR" /> }).await;
    let before = today_iso();
    // A filter changes the picture, never the file.
    click(&button(&host, "1W")).await;
    let csv = download(&button(&host, "CSV")).await;
    let json = download(&button(&host, "JSON")).await;
    // Midnight may pass in between.
    let named = |name: &str, extension: &str| {
        [before.clone(), today_iso()]
            .iter()
            .any(|day| name == format!("openinventory-value-history-{day}.{extension}"))
    };
    assert!(named(&csv.name, "csv"), "{}", csv.name);
    assert!(named(&json.name, "json"), "{}", json.name);
    assert_eq!(csv.mime_type, "text/csv;charset=utf-8");
    assert_eq!(json.mime_type, "application/json;charset=utf-8");
    let mut lines = csv.text.split("\r\n");
    let header =
        "\u{FEFF}\"Date\",\"Total value\",\"Inventory value\",\"Storage value\",\"Currency\"";
    assert_eq!(lines.next(), Some(header));
    assert_eq!(
        lines.next(),
        Some(r#""2024-12-01T12:00:00.000Z","900.1","500","400.1","EUR""#)
    );
    assert_eq!(lines.count(), 9);
    let exported: serde_json::Value = serde_json::from_str(&json.text).unwrap();
    assert_eq!(exported.as_array().unwrap().len(), 9);
    assert_eq!(exported[0]["takenAt"], first);
    assert_eq!(exported[0]["currency"], "EUR");
}

#[wasm_bindgen_test]
async fn the_charms_line_shows_only_when_charms_have_value() {
    let data = RwSignal::new(shared("partial"));
    let host = mount(move || view! { <PortfolioHero dashboard=data currency="USD" /> }).await;
    assert!(!shows_text(&host, "Charms"));
    assert!(shows_text(&host, "1/3 units"));
    data.update(|data| Arc::make_mut(data).totals.charms_value = 12.0);
    settle().await;
    assert!(shows_text(&host, "Charms$12.00not in total"));
}

#[wasm_bindgen_test]
async fn a_chart_needs_two_snapshots_and_the_live_value() {
    let data = RwSignal::new(shared("empty"));
    let host = mount(move || view! { <PortfolioHero dashboard=data currency="USD" /> }).await;
    let short = "History builds up as OpenInventory records an hourly snapshot";
    data.update(|data| Arc::make_mut(data).history = history(2));
    settle().await;
    assert!(shows_text(&host, short));
    data.update(|data| Arc::make_mut(data).history = history(3));
    settle().await;
    assert!(!shows_text(&host, short));
    button(&host, "CSV");
}

#[wasm_bindgen_test]
async fn new_numbers_keep_the_history_filters() {
    let data = RwSignal::new(shared("full"));
    let host = mount(move || view! { <PortfolioHero dashboard=data currency="USD" /> }).await;
    let inventory = button(&host, "Inventory");
    click(&inventory).await;
    data.update(|data| Arc::make_mut(data).history[0].inventory_value += 1.0);
    settle().await;
    assert_eq!(button(&host, "Inventory"), inventory);
    assert!(pressed(&inventory));
}

#[wasm_bindgen_test]
async fn an_insight_opens_its_item() {
    let insights = dashboard("full").insights;
    let host = mount_at("/", move || {
        view! { <Insights insights=insights currency="USD" /> }
    })
    .await;
    let links = all(&host, "a");
    let address = |link: &HtmlElement| link.get_attribute("href").unwrap();
    assert_eq!(address(&links[0]), "/items?q=a1%3A1");
    click(&links[0]).await;
    assert_eq!(window().location().pathname().unwrap(), "/items");
    assert_eq!(window().location().search().unwrap(), "?q=a1%3A1");
}

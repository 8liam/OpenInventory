use crate::harness::{Screen, Start};
use gpui::{TestAppContext, point, px};
use oi_core::items::dashboard_types::Dashboard;
use oi_core::storage::config::storage_api;
use oi_server::fixture::CLOCK_MS;
use std::time::Duration;

const WEEK_MS: i64 = 7 * 86_400_000;
/// Longer than the app gathers changes before it asks again.
const REFETCH_DELAY: Duration = Duration::from_secs(1);

#[gpui::test]
fn the_page_says_what_the_accounts_are_worth(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.shows(&[
        "Dashboard",
        "Account: Parity Main",
        "$244,190.08",
        "-$77,424.59",
        "-$60,164.59",
        "-$77,142.31",
        "$213,881.76",
        "$30,308.32",
        "4/4 units",
        "106",
        "$5.70",
    ]);
}

#[gpui::test]
fn the_breakdown_changes_with_its_tab(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.shows(&["Sticker", "$149,108.20", "Knives", "$8,146.50", "Other"]);
    screen.hides(&["Factory New"]);
    screen.click("Wear");
    screen.shows(&["Factory New"]);
    screen.hides(&["Sticker", "Knives"]);
}

#[gpui::test]
fn the_chart_follows_the_range_and_the_series(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    let whole = ["Nov 23, 2025", "Nov 18, 2026", "$336K", "$234.4K"];
    screen.shows(&whole);
    screen.click("1M");
    screen.shows(&["Nov 18, 2026"]);
    screen.hides(&["Nov 23, 2025"]);
    screen.click("All time");
    screen.shows(&whole);
    let pill = screen.at("CSV").center();
    // "Storage units" is a label of the split too; the pill is the one level with the exports.
    let storage = screen.at("Storage units").center();
    assert!((storage.y - pill.y).abs() < px(8.0), "{storage:?} {pill:?}");
    screen.click("Storage units");
    screen.shows(&["Nov 23, 2025", "Nov 18, 2026"]);
    screen.hides(&["$336K", "$234.4K"]);
}

#[gpui::test]
fn the_chart_tells_the_value_under_the_pointer(cx: &mut TestAppContext) {
    const POINT: [&str; 2] = ["$325,858.66", "May 7, 9:30 AM"];
    let mut screen = Screen::open(&Start::default(), cx);
    screen.hides(&POINT);
    // The middle of the chart with its labels, where the picture has the pointer.
    let axis = screen.at("$336K");
    let chart = point(px(832.0), axis.center().y + px(80.0));
    screen.hover(chart);
    screen.shows(&POINT);
    screen.hover(screen_corner());
    screen.hides(&POINT);
}

#[gpui::test]
fn the_chart_is_drawn_anew_for_other_data_and_another_width(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.shows(&["Nov 23, 2025", "$336K"]);
    let end = screen.at("Nov 18, 2026").right();
    screen.resize((1100.0, 2400.0));
    let narrower = screen.at("Nov 18, 2026").right();
    assert!(narrower < end - px(200.0), "{end:?} {narrower:?}");

    let asked = screen.host.asked_for(storage_api::DASHBOARD);
    let mut dashboard: Dashboard = screen.host.fetch(asked.last().unwrap());
    dashboard
        .history
        .retain(|point| point.taken_at > CLOCK_MS - WEEK_MS);
    let body = serde_json::to_string(&dashboard).unwrap();
    screen.host.replace(storage_api::DASHBOARD, body);
    let mut state = screen.host.state();
    state.accounts[0].snapshot.revision += 1;
    screen.show(&state);
    screen.wait(REFETCH_DELAY);
    screen.hides(&["Nov 23, 2025"]);
    screen.shows(&["Nov 18, 2026"]);
}

const fn screen_corner() -> gpui::Point<gpui::Pixels> {
    point(px(2.0), px(2.0))
}

#[gpui::test]
fn the_history_is_exported_as_the_app_does_it(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.click("CSV");
    screen.click("JSON");
    let saved = screen.host.saved.borrow();
    let names: Vec<_> = saved.iter().map(|download| &*download.name).collect();
    assert_eq!(
        names,
        [
            "openinventory-value-history-2026-11-18.csv",
            "openinventory-value-history-2026-11-18.json",
        ]
    );
    let rows: serde_json::Value = serde_json::from_str(&saved[1].content).unwrap();
    // One line is the header.
    let lines = saved[0].content.trim_end().lines().count() - 1;
    assert!(lines > 100, "{lines}");
    assert!(rows.to_string().contains("244190.08"));
}

#[gpui::test]
fn a_refresh_asks_the_server_for_the_account_in_view(cx: &mut TestAppContext) {
    let mut screen = Screen::open(&Start::default(), cx);
    screen.host.posted.borrow_mut().clear();
    screen.click("Refresh");
    let posted = screen.host.posted.borrow();
    let [request] = &posted[..] else {
        panic!("{posted:?}");
    };
    assert!(request.path.starts_with("/api/refresh?"), "{request:?}");
    let body = request.body.as_deref().unwrap();
    assert!(body.contains(crate::harness::MAIN), "{body}");
}

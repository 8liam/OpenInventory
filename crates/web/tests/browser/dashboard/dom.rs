//! Every case of `tools/goldens/dashboard.cases.tsx`, drawn by the Rust components.

use super::samples::dashboard;
use crate::support::{Golden, Mounted, button, click, find, mount, sleep};
use leptos::prelude::*;
use leptos::tachys::view::Mountable;
use oi_core::items::dashboard_types::{Dashboard, HistoryPoint};
use oi_web::components::breakdown_panel::{BreakdownPanel, BreakdownPanelSkeleton, HeadingLevel};
use oi_web::components::history_panel::HistoryPanel;
use oi_web::components::insights::InsightsSkeleton;
use oi_web::components::portfolio_hero::{PortfolioHero, PortfolioHeroSkeleton};
use std::time::Duration;
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/dashboard.json");
/// Long enough for a resize observer to report.
const LAID_OUT: Duration = Duration::from_millis(100);

/// Mounts a view in a box as wide as the recorder's, does what the user does, and compares the box
/// with the case.
macro_rules! same_dom {
    ($name:literal, [$($press:literal),*], $($view:tt)*) => {{
        let host = mount(|| view! { <div style="width: 1280px">$($view)*</div> }).await;
        compare(&host, $name, &[$($press),*]).await;
    }};
}

async fn compare<M: Mountable>(host: &Mounted<M>, name: &str, presses: &[&str]) {
    for press in presses {
        click(&button(host, press)).await;
    }
    sleep(LAID_OUT).await;
    Golden::new(GOLDEN).assert(name, &find(host, "div"));
}

fn full() -> Dashboard {
    dashboard("full")
}

fn all() -> Vec<HistoryPoint> {
    full().history
}

fn last() -> Vec<HistoryPoint> {
    all().split_off(all().len() - 1)
}

#[wasm_bindgen_test]
async fn breakdowns() {
    same_dom!("breakdown", [], <BreakdownPanel dashboard=full() currency="USD" />);
    same_dom!("breakdown by rarity", ["Rarity"], <BreakdownPanel dashboard=full() currency="USD" />);
    same_dom!("breakdown by wear", ["Wear"], <BreakdownPanel dashboard=full() currency="USD" />);
    same_dom!(
        "breakdown by location",
        ["Location"],
        <BreakdownPanel dashboard=full() currency="USD" />
    );
    same_dom!(
        "breakdown as an h4",
        [],
        <BreakdownPanel
            dashboard=full()
            currency="USD"
            class="mt-4"
            heading_level=HeadingLevel::Four
        />
    );
    same_dom!(
        "breakdown of nothing",
        [],
        <BreakdownPanel dashboard=dashboard("empty") currency="USD" />
    );
    same_dom!("breakdown skeleton", [], <BreakdownPanelSkeleton class="self-start" />);
}

#[wasm_bindgen_test]
async fn histories() {
    same_dom!("history", [], <HistoryPanel history=all() currency="EUR" />);
    same_dom!(
        "history of storage this week",
        ["Storage units", "1W"],
        <HistoryPanel history=all() currency="EUR" />
    );
    same_dom!(
        "history of inventory this year",
        ["Inventory", "3M"],
        <HistoryPanel history=all() currency="EUR" />
    );
    same_dom!("history of one point", [], <HistoryPanel history=last() currency="USD" />);
    same_dom!(
        "history of nothing",
        [],
        <HistoryPanel history=vec![] currency="USD" />
    );
}

#[wasm_bindgen_test]
async fn heroes() {
    same_dom!("hero", [], <PortfolioHero dashboard=full() currency="USD" />);
    same_dom!(
        "hero with units loading",
        [],
        <PortfolioHero dashboard=dashboard("partial") currency="USD" />
    );
    same_dom!("hero of nothing", [], <PortfolioHero dashboard=dashboard("empty") currency="JPY" />);
    same_dom!("hero skeleton", [], <PortfolioHeroSkeleton />);
    same_dom!("insights skeleton", [], <InsightsSkeleton />);
}

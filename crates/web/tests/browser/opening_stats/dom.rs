//! Every case of `tools/goldens/opening-stats.cases.tsx`, drawn by the Rust components.

use super::samples::stats;
use crate::items::samples::OutOfSight;
use crate::support::{Golden, mount};
use leptos::prelude::*;
use oi_core::cases::types::{CaseStats, OpeningKind};
use oi_web::components::case_rarity_insights::CaseRarityInsights;
use oi_web::components::case_summary::CaseSummary;
use oi_web::components::cases_skeleton::{CasesBodySkeleton, CasesSkeleton};
use oi_web::components::kind_pills::KindPills;
use oi_web::components::opening_list::OpeningList;
use oi_web::components::pulled_list::PulledList;
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/opening-stats.json");

/// Mounts a view and compares it with the case of the same name.
macro_rules! same_dom {
    ($name:literal, $($view:tt)*) => {{
        let host = mount(move || view! { $($view)* }).await;
        Golden::new(GOLDEN).assert($name, &host);
    }};
}

fn souvenirs() -> CaseStats {
    CaseStats {
        kind: OpeningKind::Souvenir,
        ..stats("capsuleEmpty")
    }
}

#[wasm_bindgen_test]
async fn summaries() {
    same_dom!("summary of cases", <CaseSummary stats=stats("case") />);
    same_dom!("summary before the first gold", <CaseSummary stats=stats("beginner") />);
    same_dom!("summary of trade-ups", <CaseSummary stats=stats("tradeUp") />);
    same_dom!("summary of souvenirs", <CaseSummary stats=souvenirs() />);
}

#[wasm_bindgen_test]
async fn pills() {
    same_dom!(
        "kind pills",
        <KindPills
            selected=OpeningKind::Souvenir
            counts=stats("case").kind_counts
            on_select=|_| ()
        />
    );
    same_dom!("kind pills loading", <KindPills selected=OpeningKind::Case on_select=|_| () />);
}

#[wasm_bindgen_test]
async fn rarities() {
    same_dom!("rarities", <CaseRarityInsights stats=stats("case") />);
    same_dom!("rarities of a beginner", <CaseRarityInsights stats=stats("beginner") />);
    same_dom!("rarities none known", <CaseRarityInsights stats=stats("unknown") />);
}

#[wasm_bindgen_test]
async fn lists() {
    let _far_below = OutOfSight::new();
    let stats = stats("case");
    let (rarest, recent, top_items) = (stats.rarest, stats.recent, stats.top_items);
    same_dom!("rarest openings", <OpeningList openings=rarest empty_text="None yet." />);
    same_dom!("recent openings", <OpeningList openings=recent empty_text="None yet." />);
    same_dom!("no openings", <OpeningList openings=vec![] empty_text="None yet." />);
    same_dom!("pulled items", <PulledList items=top_items />);
    same_dom!("no pulled items", <PulledList items=vec![] />);
}

#[wasm_bindgen_test]
async fn skeletons() {
    same_dom!("cases skeleton", <CasesSkeleton />);
    same_dom!("cases body skeleton", <CasesBodySkeleton />);
}

//! The behaviour tests beside the React components, ported where the recorded DOM does not
//! already say it.

use super::samples::{COUNTS, stats};
use crate::support::{all, button, click, exists, find, mount, settle, shows_text};
use leptos::prelude::*;
use oi_core::cases::types::{CaseTier, OpeningKind};
use oi_web::components::case_rarity_insights::CaseRarityInsights;
use oi_web::components::kind_pills::KindPills;
use oi_web::components::odds_luck_chart::OddsLuckChart;
use oi_web::components::opening_list::OpeningList;
use oi_web::components::pulled_list::PulledList;
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
async fn a_pill_reports_its_kind_and_the_page_decides() {
    let picked = RwSignal::new(Vec::new());
    let selected = RwSignal::new(OpeningKind::Case);
    let host = mount(move || {
        view! {
            <KindPills
                selected=selected
                counts=COUNTS
                on_select=move |kind| picked.update(|picked| picked.push(kind))
            />
        }
    })
    .await;
    let drops = button(&host, "Drops 3");
    click(&drops).await;
    assert_eq!(picked.get_untracked(), [OpeningKind::Drop]);
    assert_eq!(
        drops.get_attribute("aria-pressed").as_deref(),
        Some("false")
    );
    selected.set(OpeningKind::Drop);
    settle().await;
    assert_eq!(drops.get_attribute("aria-pressed").as_deref(), Some("true"));
    button(&host, "Souvenirs 1,200");
}

#[wasm_bindgen_test]
async fn new_numbers_leave_an_open_explanation_open() {
    let data = RwSignal::new(stats("case"));
    let host = mount(move || view! { <CaseRarityInsights stats=data /> }).await;
    let explainer = find(&host, "details");
    explainer.set_attribute("open", "").unwrap();
    data.update(|data| data.case_rarities[0].since_last = 1003);
    settle().await;
    assert!(shows_text(&host, "Up to 1,003"));
    assert_eq!(find(&host, "details"), explainer);
    data.update(|data| {
        for rarity in &mut data.case_rarities {
            rarity.uncertain = false;
        }
    });
    settle().await;
    assert!(!exists(&host, "details"));
    assert!(!shows_text(&host, "Up to"));
}

#[wasm_bindgen_test]
async fn no_tiers_means_no_odds_chart() {
    let mut data = stats("case");
    data.case_rarities.clear();
    data.total = 5;
    let host = mount(move || view! { <CaseRarityInsights stats=data /> }).await;
    assert!(!exists(&host, "[role=group]"));
    assert!(shows_text(
        &host,
        "5 openings with an unknown rarity excluded"
    ));
}

#[wasm_bindgen_test]
async fn a_rarity_far_from_its_odds_reads_as_unusual() {
    let mut rarities = stats("case").case_rarities;
    for rarity in &mut rarities {
        if rarity.key == CaseTier::Covert {
            rarity.slice.count = 40;
        }
    }
    let host = mount(move || view! { <OddsLuckChart rarities=rarities total=120_u32 /> }).await;
    let rows = all(&host, "[role=group]");
    assert_eq!(rows.len(), 5);
    let covert = rows[1].get_attribute("aria-label").unwrap();
    assert!(covert.starts_with("Covert: 40 pulled"), "{covert}");
    assert!(covert.ends_with("Unusually high."), "{covert}");
}

#[wasm_bindgen_test]
async fn two_pulls_of_one_item_in_a_second_are_two_rows() {
    let pull = stats("case").rarest[1].clone();
    let openings = vec![pull.clone(), pull];
    let host =
        mount(move || view! { <OpeningList openings=openings empty_text="None yet." /> }).await;
    assert_eq!(all(&host, "li").len(), 2);
    assert!(shows_text(&host, "Prisma Case"));
}

#[wasm_bindgen_test]
async fn new_counts_reach_the_rows_that_are_there() {
    let items = RwSignal::new(stats("case").top_items);
    let host = mount(move || view! { <PulledList items=items /> }).await;
    let row = all(&host, "li").remove(0);
    assert!(shows_text(&row, "×1,234"));
    items.update(|items| {
        items[0].count = 1235;
        items.reverse();
    });
    settle().await;
    assert!(shows_text(&row, "×1,235"));
    assert_eq!(all(&host, "li")[1], row);
}

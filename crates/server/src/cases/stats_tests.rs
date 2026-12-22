use std::sync::Arc;

use jiff::tz::TimeZone;
use oi_core::cases::types::{CaseStats, CaseTier, OpeningKind};

use super::CaseStatsCache;
use super::stats::build_case_stats;
use super::types::{HistoryEvent, HistoryItem};
use crate::test_support::{OTHER_STEAM_ID, STEAM_ID, TestDb, utc_plus_ten};

const DAY: i64 = 86_400_000;
/// 2026-01-01T00:00:00Z
const NEW_YEAR: i64 = 1_767_225_600_000;

fn item(name: &str, kind: &str, color: &str) -> HistoryItem {
    HistoryItem {
        name: name.to_owned(),
        icon: None,
        color: Some(color.to_owned()),
        kind: Some(kind.to_owned()),
        wear: None,
        stat_trak: false,
        collection: None,
    }
}

fn unlock(container: &str, gained: HistoryItem, occurred_at: i64) -> HistoryEvent {
    HistoryEvent {
        id: format!("history{occurred_at}"),
        occurred_at,
        description: "Unlocked a container".to_owned(),
        lost: vec![item(container, "CSGO_Type_WeaponCase", "b0c3d9")],
        gained: vec![gained],
    }
}

fn opening(reward: &str, color: &str, occurred_at: i64) -> HistoryEvent {
    unlock(
        "Test Case",
        item(reward, "CSGO_Type_Rifle", color),
        occurred_at,
    )
}

/// Newest first, as the database returns them: 4 March, 3 and 2 February, 1 January.
fn events() -> Vec<HistoryEvent> {
    vec![
        opening("AK-47 | Redline", "eb4b4b", NEW_YEAR + 62 * DAY),
        opening("★ Karambit | Fade", "eb4b4b", NEW_YEAR + 33 * DAY),
        opening("M4A4 | Howl", "d32ce6", NEW_YEAR + 32 * DAY),
        opening("P250 | Sand Dune", "4b69ff", NEW_YEAR),
    ]
}

fn stats(events: &[HistoryEvent], kind: OpeningKind) -> CaseStats {
    build_case_stats(events, kind, &TimeZone::UTC)
}

fn months(stats: &CaseStats) -> Vec<(&str, u32)> {
    stats
        .per_month
        .iter()
        .map(|month| (month.month.as_str(), month.count))
        .collect()
}

#[test]
fn openings_rarity_and_gold_are_counted() {
    let stats = stats(&events(), OpeningKind::Case);
    assert_eq!((stats.total, stats.gold), (4, 1));
    let rarity: Vec<_> = stats
        .rarity
        .iter()
        .map(|slice| (slice.label.as_str(), slice.count))
        .collect();
    assert_eq!(
        rarity,
        [
            ("Gold", 1),
            ("Covert", 1),
            ("Classified", 1),
            ("Mil-Spec", 1)
        ]
    );
    assert_eq!(stats.last_opened_at, Some(NEW_YEAR + 62 * DAY));
    assert_eq!(stats.first_opened_at, Some(NEW_YEAR));
}

#[test]
fn the_gold_drought_is_measured_in_both_directions() {
    let stats = stats(&events(), OpeningKind::Case);
    assert_eq!(stats.cases_since_gold, Some(1), "one case since the knife");
    assert_eq!(stats.cases_to_first_gold, Some(3), "it was the third ever");
}

#[test]
fn every_tier_of_a_case_is_tracked_even_when_never_pulled() {
    let stats = stats(&events(), OpeningKind::Case);
    let tiers: Vec<_> = stats
        .case_rarities
        .iter()
        .map(|tier| {
            (
                tier.key,
                tier.slice.count,
                tier.since_last,
                tier.has_drop,
                tier.uncertain,
            )
        })
        .collect();
    assert_eq!(
        tiers,
        [
            (CaseTier::Gold, 1, 1, true, false),
            (CaseTier::Covert, 1, 0, true, false),
            (CaseTier::Classified, 1, 2, true, false),
            (CaseTier::Restricted, 0, 4, false, false),
            (CaseTier::MilSpec, 1, 3, true, false),
        ]
    );
}

#[test]
fn a_streak_with_an_unidentified_drop_is_an_upper_bound() {
    let mut all = events();
    all.insert(0, opening("Unknown skin", "b0c3d9", NEW_YEAR + 94 * DAY));
    let stats = stats(&all, OpeningKind::Case);
    let streak = |tier| {
        let found = stats.case_rarities.iter().find(|rarity| rarity.key == tier);
        found.map(|rarity| (rarity.since_last, rarity.uncertain))
    };
    assert_eq!(streak(CaseTier::Covert), Some((1, true)));
    assert_eq!(streak(CaseTier::Restricted), Some((5, true)));
}

#[test]
fn an_account_with_no_openings_has_stats_too() {
    let stats = stats(&[], OpeningKind::Case);
    assert_eq!(stats.cases_since_gold, None);
    assert_eq!(stats.cases_to_first_gold, None);
    assert_eq!(stats.case_rarities.len(), 5);
    assert!(
        stats
            .case_rarities
            .iter()
            .all(|tier| tier.since_last == 0 && !tier.has_drop)
    );
    assert!(stats.per_month.is_empty());
}

#[test]
fn months_without_openings_are_filled_in() {
    assert_eq!(
        months(&stats(&events(), OpeningKind::Case)),
        [("2026-01", 1), ("2026-02", 2), ("2026-03", 1)]
    );
    // 10 February 2026, then 10 November 2025.
    let gapped = [
        opening("A", "4b69ff", NEW_YEAR + 40 * DAY),
        opening("B", "4b69ff", NEW_YEAR - 52 * DAY),
    ];
    assert_eq!(
        months(&stats(&gapped, OpeningKind::Case)),
        [
            ("2025-11", 1),
            ("2025-12", 0),
            ("2026-01", 0),
            ("2026-02", 1)
        ]
    );
}

#[test]
fn a_month_is_the_local_one() {
    let late = [opening("A", "4b69ff", NEW_YEAR - 1)];
    let local = build_case_stats(&late, OpeningKind::Case, &utc_plus_ten());
    assert_eq!(months(&local), [("2026-01", 1)]);
    assert_eq!(months(&stats(&late, OpeningKind::Case)), [("2025-12", 1)]);
}

#[test]
fn the_same_history_breaks_down_by_kind() {
    let mut all = events();
    let sticker = item("Sticker | Test", "CSGO_Tool_Sticker", "4b69ff");
    all.insert(0, unlock("Test Capsule", sticker, NEW_YEAR + 90 * DAY));
    let capsules = stats(&all, OpeningKind::Capsule);
    assert_eq!(capsules.total, 1);
    assert_eq!(capsules.kind_counts.case, 4);
    assert_eq!(capsules.kind_counts.capsule, 1);
    assert_eq!(capsules.top_cases[0].name, "Test Capsule");
    assert_eq!(capsules.cases_since_gold, None);
    assert!(capsules.case_rarities.is_empty());
    assert_eq!(stats(&all, OpeningKind::Case).total, 4);
}

#[test]
fn the_rarest_pulls_are_gold_then_by_rarity_then_newest() {
    let mut all = events();
    all.push(opening("Older | Covert", "eb4b4b", NEW_YEAR - DAY));
    let stats = stats(&all, OpeningKind::Case);
    let names: Vec<&str> = stats.rarest.iter().map(|o| o.item_name.as_str()).collect();
    assert_eq!(
        names,
        [
            "★ Karambit | Fade",
            "AK-47 | Redline",
            "Older | Covert",
            "M4A4 | Howl",
            "P250 | Sand Dune"
        ]
    );
}

#[test]
fn a_knife_is_gold_without_the_star_or_the_usual_colour() {
    let knife = item("Bowie Knife | Tiger Tooth", "CSGO_Type_Knife", "e4ae39");
    let stats = stats(&[unlock("Test Case", knife, NEW_YEAR)], OpeningKind::Case);
    assert_eq!(stats.gold, 1);
    assert!(stats.rarest[0].is_gold);
}

#[test]
fn collection_packages_are_not_cases() {
    let mut all = events();
    let rifle = item("M249 | Submerged", "CSGO_Type_Rifle", "b0c3d9");
    all.insert(
        0,
        unlock("Anubis Collection Package", rifle, NEW_YEAR + 90 * DAY),
    );
    assert_eq!(stats(&all, OpeningKind::Case).total, 4);
}

#[test]
fn cached_stats_last_until_new_history_is_stored() {
    let TestDb { db, .. } = &TestDb::new();
    let cache = CaseStatsCache::new(Arc::clone(db), TimeZone::UTC);
    let get = |steam_id| cache.get(steam_id, OpeningKind::Case).unwrap();
    db.save_history_events(STEAM_ID, &events()[1..]).unwrap();
    let first = get(STEAM_ID);
    assert_eq!(first.total, 3);
    assert_eq!(get(OTHER_STEAM_ID).total, 0);
    // Rows the store already had change nothing.
    assert_eq!(db.save_history_events(STEAM_ID, &events()[1..]).unwrap(), 0);
    assert!(Arc::ptr_eq(&first, &get(STEAM_ID)));
    assert_eq!(cache.get(STEAM_ID, OpeningKind::Drop).unwrap().total, 0);

    db.save_history_events(STEAM_ID, &events()).unwrap();
    assert_eq!(get(STEAM_ID).total, 4);
}

//! Results recorded from the TypeScript app (`fixtures/golden/core/record-logic.ts`) against the
//! ported logic.
#![allow(
    clippy::unwrap_used,
    reason = "clippy exempts test functions but not the helpers they share"
)]

use std::collections::BTreeSet;

use oi_core::cases::odds_luck::compare_to_odds;
use oi_core::items::dashboard_types::HistoryPoint;
use oi_core::items::export_csv::{history_to_csv, history_to_json, items_to_csv, items_to_json};
use oi_core::items::item_search::matches_item;
use oi_core::items::patterns::resolve_pattern_tier;
use oi_core::items::patterns::types::PatternTierSubject;
use oi_core::items::types::ItemView;
use oi_core::organiser::plan::compute_plan;
use oi_core::organiser::types::{MovePlan, OrganiserRule, PlanInput, PlanProblem, PlannerItem};
use oi_core::organiser::validate::parse_rules;
use oi_core::settings::parse::parse_stored_settings;
use oi_core::storage::types::StorageUnit;
use oi_core::utils::smooth_path::{PlotPoint, monotone_path};
use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

macro_rules! golden {
    ($name:literal) => {
        include_str!(concat!(
            "../../../fixtures/golden/core/logic/",
            $name,
            ".jsonl"
        ))
    };
}

fn cases<T: DeserializeOwned>(golden: &str) -> Vec<T> {
    let cases: Vec<T> = golden
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect();
    assert!(!cases.is_empty());
    cases
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Export {
    items: Vec<ItemView>,
    history: Vec<HistoryPoint>,
    items_csv: String,
    items_json: String,
    history_csv: String,
    history_json: String,
    empty_json: String,
}

fn export() -> Export {
    cases(golden!("export")).remove(0)
}

#[test]
fn downloads_are_byte_identical() {
    let export = export();
    assert_eq!(items_to_csv(&export.items, "USD"), export.items_csv);
    assert_eq!(
        items_to_json(&export.items, "USD").unwrap(),
        export.items_json
    );
    assert_eq!(history_to_csv(&export.history, "EUR"), export.history_csv);
    assert_eq!(
        history_to_json(&export.history, "EUR").unwrap(),
        export.history_json
    );
    assert_eq!(items_to_json(&[], "USD").unwrap(), export.empty_json);
}

#[test]
fn search_finds_the_same_items() {
    #[derive(Deserialize)]
    struct Search {
        query: String,
        hits: Vec<usize>,
        account: bool,
    }
    let items = export().items;
    // What `makeItem` in `test/fixtures.ts` builds, as far as search can see.
    let plain = ItemView {
        id: "item-1".to_owned(),
        name: "AK-47 | Redline".to_owned(),
        market_hash_name: Some("AK-47 | Redline (Field-Tested)".to_owned()),
        custom_name: None,
        note: None,
        stickers: Vec::new(),
        charms: Vec::new(),
        location_id: "inventory".to_owned(),
        location_name: "Inventory".to_owned(),
        ..items[0].clone()
    };
    for Search {
        query,
        hits,
        account,
    } in cases(golden!("search"))
    {
        let found: Vec<usize> = (0..items.len())
            .filter(|at| matches_item(&items[*at], &query, None))
            .collect();
        assert_eq!(found, hits, "{query:?}");
        let by_account = matches_item(&plain, &query, Some("Boss · Trade ΑΣ"));
        assert_eq!(by_account, account, "{query:?} with an account");
    }
}

#[test]
fn every_seed_of_every_finish_gets_the_same_tier() {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Pattern {
        name: String,
        paint_index: Option<u32>,
        tiers: String,
        kinds: BTreeSet<String>,
    }
    for pattern in cases::<Pattern>(golden!("patterns")) {
        let name = format!("★ StatTrak™ {}", pattern.name);
        let mut kinds = BTreeSet::new();
        let tiers: String = (0..=1000)
            .map(|seed| {
                let found = resolve_pattern_tier(PatternTierSubject {
                    name: &name,
                    paint_seed: Some(seed),
                    paint_index: pattern.paint_index,
                });
                found.map_or_else(
                    || "0".to_owned(),
                    |found| {
                        kinds.insert(format!(
                            "{}/{}/{}",
                            found.group, found.label, found.tier_count
                        ));
                        found.tier.to_string()
                    },
                )
            })
            .collect();
        assert_eq!(tiers, pattern.tiers, "{name} {:?}", pattern.paint_index);
        assert_eq!(kinds, pattern.kinds, "{name} {:?}", pattern.paint_index);
    }
}

#[test]
fn chart_paths_are_identical() {
    #[derive(Deserialize)]
    struct Path {
        points: Vec<Point>,
        path: String,
    }
    #[derive(Deserialize)]
    struct Point {
        x: f64,
        y: f64,
    }
    for Path { points, path } in cases(golden!("paths")) {
        let points: Vec<PlotPoint> = points
            .into_iter()
            .map(|Point { x, y }| PlotPoint { x, y })
            .collect();
        assert_eq!(monotone_path(&points), path);
    }
}

#[test]
fn odds_comparisons_are_identical_to_the_last_bit() {
    #[derive(Deserialize)]
    struct Odds {
        count: u32,
        total: u32,
        odds: f64,
        expected: f64,
        deviation: f64,
        position: f64,
        status: String,
    }
    for odds in cases::<Odds>(golden!("odds")) {
        let luck = compare_to_odds(odds.count, odds.total, odds.odds);
        assert_eq!(
            (
                luck.expected,
                luck.deviation,
                luck.position,
                luck.status.as_str()
            ),
            (
                odds.expected,
                odds.deviation,
                odds.position,
                odds.status.as_str()
            )
        );
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct RecordedItem {
    id: String,
    name: String,
    market_hash_name: Option<String>,
    custom_name: Option<String>,
    category: String,
    rarity_name: Option<String>,
    collections: Vec<String>,
    location_id: String,
}

impl RecordedItem {
    fn planner(&self) -> PlannerItem<'_> {
        PlannerItem {
            id: &self.id,
            name: &self.name,
            market_hash_name: self.market_hash_name.as_deref(),
            custom_name: self.custom_name.as_deref(),
            category: &self.category,
            rarity_name: self.rarity_name.as_deref(),
            collections: &self.collections,
            location_id: &self.location_id,
        }
    }
}

fn problem_json(problem: &PlanProblem) -> Value {
    let kind = problem.kind().as_str();
    match problem {
        PlanProblem::UnitNotLoaded { unit_id, unit_name } => {
            json!({ "kind": kind, "unitId": unit_id, "unitName": unit_name })
        }
        PlanProblem::TargetMissing { rule_id } => json!({ "kind": kind, "ruleId": rule_id }),
        PlanProblem::TargetFull {
            unit_id,
            unit_name,
            unplaced,
        } => json!({
            "kind": kind, "unitId": unit_id, "unitName": unit_name, "unplaced": unplaced,
        }),
        PlanProblem::SwapBlocked { unplaced } => json!({ "kind": kind, "unplaced": unplaced }),
    }
}

/// The plan as the TypeScript app shapes it.
fn plan_json(plan: &MovePlan) -> Value {
    let steps = plan.steps.iter().map(|step| {
        json!({
            "from": step.from, "to": step.to,
            "fromName": step.from_name, "toName": step.to_name,
            "itemIds": step.item_ids, "viaInventory": step.via_inventory,
        })
    });
    let unit_changes = plan.unit_changes.iter().map(|change| {
        json!({
            "unitId": change.unit_id, "name": change.name,
            "before": change.before, "after": change.after,
            "incoming": change.incoming, "outgoing": change.outgoing,
        })
    });
    let rule_reports = plan.rule_reports.iter().map(|report| {
        json!({
            "ruleId": report.rule_id, "matched": report.matched,
            "alreadyInPlace": report.already_in_place,
            "moving": report.moving, "unplaced": report.unplaced,
        })
    });
    json!({
        "steps": steps.collect::<Vec<_>>(),
        "itemsToMove": plan.items_to_move,
        "gcActions": plan.gc_actions,
        "unitChanges": unit_changes.collect::<Vec<_>>(),
        "ruleReports": rule_reports.collect::<Vec<_>>(),
        "problems": plan.problems.iter().map(problem_json).collect::<Vec<_>>(),
        "blocked": plan.blocked,
        "executable": plan.executable,
    })
}

#[test]
fn plans_are_identical() {
    #[derive(Deserialize)]
    struct Plan {
        input: Input,
        plan: Value,
    }
    #[derive(Deserialize)]
    struct Input {
        items: Vec<RecordedItem>,
        units: Vec<StorageUnit>,
        rules: Vec<OrganiserRule>,
    }
    for (at, Plan { input, plan }) in cases(golden!("plans")).into_iter().enumerate() {
        let items: Vec<PlannerItem<'_>> = input.items.iter().map(RecordedItem::planner).collect();
        let computed = compute_plan(&PlanInput {
            items: &items,
            units: &input.units,
            rules: &input.rules,
        });
        assert_eq!(plan_json(&computed), plan, "plan {at}");
    }
}

#[test]
fn saved_rules_pass_or_fail_the_same_checks() {
    #[derive(Deserialize)]
    struct Rules {
        input: Value,
        rules: Option<Value>,
        path: Option<String>,
        message: Option<String>,
    }
    for case in cases::<Rules>(golden!("rules")) {
        match parse_rules(case.input) {
            Ok(rules) => assert_eq!(Some(serde_json::to_value(rules).unwrap()), case.rules),
            Err(error) => assert_eq!(
                (Some(error.to_string()), Some(error.path)),
                (case.message, case.path)
            ),
        }
    }
}

#[test]
fn stored_settings_are_repaired_to_the_same_bytes() {
    #[derive(Deserialize)]
    struct Stored {
        raw: String,
        stored: String,
    }
    for Stored { raw, stored } in cases(golden!("settings")) {
        let settings = parse_stored_settings(Some(&raw));
        assert_eq!(serde_json::to_string(&settings).unwrap(), stored, "{raw}");
    }
}

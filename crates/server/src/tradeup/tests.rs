use std::sync::Arc;

use oi_core::items::tradeup_types::{
    Refusable, TradeUpFinderOptions, TradeUpFinderResponse, TradeUpOdds, TradeUpOutcome,
    TradeUpStatTrakFilter,
};
use oi_core::tradeup::config::RARITIES;
use serde_json::{Value, json};

use super::*;
use crate::items::catalog::Skin;
use crate::prices::PriceBook;
use crate::test_support::{NOW, book_of, gc_item, item_view};

/// An owned skin with the item data record it resolves to.
struct Owned {
    view: ItemView,
    skin: Arc<Skin>,
}

/// Paint kits of the test skins. The covert ones drop from a case; `NO_CASE` does not.
const BASE: u32 = 1;
const NARROW: u32 = 2;
const COVERT: u32 = 3;
const NO_CASE: u32 = 4;
const OUTPUT_A: u32 = 5;
const OUTPUT_B: u32 = 6;
const NARROW_COVERT: u32 = 7;

fn skin(paint: u32, name: &str, rarity: &str, range: (f64, f64)) -> Vec<Value> {
    let wears = [
        "Factory New",
        "Minimal Wear",
        "Field-Tested",
        "Well-Worn",
        "Battle-Scarred",
    ];
    let records = wears.iter().flat_map(|wear| {
        [false, true].map(|stat_trak| {
            json!({
                "skin_id": format!("skin-{paint}"), "name": name, "market_hash_name": name,
                "weapon": {"weapon_id": 7}, "paint_index": paint.to_string(),
                "stattrak": stat_trak, "souvenir": false, "wear": {"name": wear},
                "rarity": {"id": rarity, "color": "#fff"},
                "min_float": range.0, "max_float": range.1,
            })
        })
    });
    records.collect()
}

fn catalog() -> Catalog {
    let base = RARITIES[0].id;
    let next = RARITIES[1].id;
    let mut skins = [
        skin(BASE, "In", base, (0.0, 1.0)),
        skin(NARROW, "In Narrow", base, (0.06, 0.8)),
        skin(COVERT, "Covert", COVERT_RARITY, (0.0, 1.0)),
        skin(NO_CASE, "Contraband", COVERT_RARITY, (0.0, 1.0)),
        skin(NARROW_COVERT, "Covert Narrow", COVERT_RARITY, (0.06, 0.8)),
        skin(OUTPUT_A, "Out A", next, (0.0, 1.0)),
        skin(OUTPUT_B, "Out B", next, (0.0, 0.5)),
    ]
    .concat();
    for (id, name) in [("k1", "★ Bayonet"), ("k2", "★ Karambit")] {
        skins.push(json!({
            "skin_id": id, "name": format!("{name} | Fade (Factory New)"),
            "market_hash_name": format!("{name} | Fade (Factory New)"),
            "weapon": {"weapon_id": 500}, "paint_index": "38",
            "wear": {"name": "Factory New"}, "min_float": 0, "max_float": 0.08,
        }));
        let stat_trak = format!("{} | Fade (Factory New)", name.replace("★", "★ StatTrak™"));
        skins.push(json!({
            "skin_id": id, "name": stat_trak, "market_hash_name": stat_trak, "stattrak": true,
            "weapon": {"weapon_id": 500}, "paint_index": "38",
            "wear": {"name": "Factory New"}, "min_float": 0, "max_float": 0.08,
        }));
    }
    let collected = [BASE, NARROW, OUTPUT_A, OUTPUT_B].map(|paint| format!("skin-{paint}"));
    Catalog::from_json(json!({
        "skins_not_grouped": skins,
        "collections": [{
            "id": "C1", "name": "Collection",
            "contains": collected.map(|id| json!({"id": id})),
        }],
        "crates": [{
            "name": "Case",
            "contains": [{"id": format!("skin-{COVERT}")}, {"id": format!("skin-{NARROW_COVERT}")}],
            "contains_rare": [
                {"id": "k1", "name": "★ Bayonet | Fade"},
                {"id": "k2", "name": "★ Karambit | Fade"},
            ],
        }],
    }))
}

fn prices() -> PriceBook {
    book_of(
        &[
            ("★ Bayonet | Fade (Factory New)", 100.0),
            ("★ Karambit | Fade (Factory New)", 80.0),
            ("★ StatTrak™ Bayonet | Fade (Factory New)", 150.0),
            ("★ StatTrak™ Karambit | Fade (Factory New)", 130.0),
            ("Out A", 100.0),
            ("Out B", 50.0),
        ],
        NOW,
    )
}

struct Setup {
    catalog: Catalog,
    prices: PriceBook,
}

impl Setup {
    fn new() -> Self {
        Self {
            catalog: catalog(),
            prices: prices(),
        }
    }

    fn own(&self, id: &str, paint: u32, wear: f64, price: Option<f64>) -> Owned {
        self.own_kind(id, paint, wear, price, false)
    }

    fn own_kind(
        &self,
        id: &str,
        paint: u32,
        wear: f64,
        price: Option<f64>,
        stat_trak: bool,
    ) -> Owned {
        let kills =
            json!([{"def_index": 80, "value_bytes": {"type": "Buffer", "data": [0, 0, 0, 0]}}]);
        let raw = gc_item(json!({
            "id": "1", "def_index": 7, "paint_index": paint, "paint_wear": wear,
            "attribute": if stat_trak { kills } else { json!([]) },
        }));
        Owned {
            view: ItemView {
                price,
                wear: Some(wear),
                ..item_view(id)
            },
            skin: self.catalog.describe(&raw, NOW).skin.unwrap(),
        }
    }

    /// Six covert skins, a to f, at 10 each.
    fn coverts(&self) -> Vec<Owned> {
        let ids = ["a", "b", "c", "d", "e", "f"].into_iter();
        ids.map(|id| self.own(id, COVERT, 0.1, Some(10.0)))
            .collect()
    }

    /// Ten skins of the lowest rarity, s0 to s9, at 1 each.
    fn ten(&self, paint: u32, wear: f64) -> Vec<Owned> {
        (0..10)
            .map(|i| self.own(&format!("s{i}"), paint, wear, Some(1.0)))
            .collect()
    }

    fn odds(&self, owned: &[Owned], ids: &[&str], rarity: &str) -> Result<TradeUpOdds, String> {
        let candidates = candidates_of(owned);
        let (catalog, prices) = (&self.catalog, &self.prices);
        match compute_trade_up(&candidates, ids, rarity, catalog, prices, "USD") {
            Refusable::Ready(odds) => Ok(odds),
            Refusable::Refused { reason } => Err(reason),
        }
    }

    /// Odds of using everything owned.
    fn all(&self, owned: &[Owned], rarity: &str) -> Result<TradeUpOdds, String> {
        let ids: Vec<&str> = owned.iter().map(|item| item.view.id.as_str()).collect();
        self.odds(owned, &ids, rarity)
    }

    fn listed(&self, owned: &[Owned], rarity: &str) -> Vec<String> {
        let candidates = candidates_of(owned);
        match list_trade_up_candidates(&candidates, rarity, &self.catalog, "USD") {
            Refusable::Ready(list) => list.candidates.iter().map(|view| view.id.clone()).collect(),
            Refusable::Refused { reason } => panic!("{reason}"),
        }
    }

    fn find(&self, owned: &[Owned], rarity: &str, include_storage: bool) -> TradeUpFinderResponse {
        let options = TradeUpFinderOptions {
            rarity_id: rarity.to_owned(),
            stat_trak: TradeUpStatTrakFilter::All,
            include_storage,
        };
        let candidates = candidates_of(owned);
        find_trade_ups(&candidates, &options, &self.catalog, &self.prices, "USD")
    }
}

fn candidates_of(owned: &[Owned]) -> Vec<TradeUpCandidate<'_>> {
    owned
        .iter()
        .map(|item| TradeUpCandidate {
            view: &item.view,
            skin: &item.skin,
        })
        .collect()
}

fn base_rarity() -> &'static str {
    RARITIES[0].id
}

fn close(value: Option<f64>, expected: f64) -> bool {
    value.is_some_and(|value| (value - expected).abs() < 1e-9)
}

fn float_of(outcomes: &[TradeUpOutcome], name: &str) -> Option<f64> {
    outcomes.iter().find(|outcome| outcome.name == name)?.float
}

#[test]
fn covert_trade_ups_list_only_skins_with_a_knife_pool() {
    let setup = Setup::new();
    let mut owned = setup.coverts();
    owned.push(setup.own("x", NO_CASE, 0.1, Some(10.0)));
    owned.push(setup.own("cheap", COVERT, 0.1, Some(5.0)));
    assert_eq!(
        setup.listed(&owned, COVERT_RARITY),
        ["cheap", "a", "b", "c", "d", "e", "f"]
    );
}

#[test]
fn covert_odds_split_evenly_across_the_knife_pool_and_sum_to_one() {
    let setup = Setup::new();
    let ids = ["a", "b", "c", "d", "e"];
    let odds = setup.odds(&setup.coverts(), &ids, COVERT_RARITY).unwrap();
    assert_eq!((odds.input_count, odds.selected), (5, 5));
    let names: Vec<&str> = odds.outcomes.iter().map(|o| o.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "★ Bayonet | Fade (Factory New)",
            "★ Karambit | Fade (Factory New)"
        ]
    );
    let sum: f64 = odds
        .outcomes
        .iter()
        .map(|outcome| outcome.probability)
        .sum();
    assert!(close(Some(sum), 1.0));
    assert_eq!(odds.expected_value, 90.0);
    assert_eq!(odds.input_cost, 50.0);
    assert_eq!(odds.chance_to_profit, 1.0);
}

#[test]
fn a_selection_that_cannot_be_used_says_why() {
    let setup = Setup::new();
    let mut owned = setup.coverts();
    owned.push(setup.own_kind("st", COVERT, 0.1, Some(10.0), true));
    let refused = |ids: &[&str], rarity| setup.odds(&owned, ids, rarity).unwrap_err();
    for (ids, reason) in [
        (
            &["a", "b", "c", "d", "e", "f"][..],
            "A trade-up takes 5 skins.",
        ),
        (&["a", "st"], "StatTrak and normal skins can't be mixed."),
        (
            &["nope"],
            "Some selected skins can no longer be used. Reselect them.",
        ),
        (&[], "Select skins to see the odds."),
    ] {
        assert_eq!(refused(ids, COVERT_RARITY), reason);
    }
    assert_eq!(
        refused(&["a"], "rarity_ancient"),
        "This rarity cannot be traded up."
    );
}

#[test]
fn the_finder_ranks_full_contracts_and_leaves_out_stored_and_locked_items() {
    let setup = Setup::new();
    let mut owned = setup.coverts();
    owned[5].view.price = Some(20.0);
    let mut locked = setup.own("locked", COVERT, 0.1, Some(10.0));
    locked.view.tradable_after = Some(1);
    let mut stored = setup.own("stored", COVERT, 0.1, Some(10.0));
    stored.view.location_id = "unit".to_owned();
    owned.extend([locked, stored]);

    let found = setup.find(&owned, COVERT_RARITY, false);
    let contracts: Vec<_> = found
        .results
        .iter()
        .map(|result| (result.input_ids.join(""), result.profit))
        .collect();
    assert_eq!(
        contracts,
        [("abcde".to_owned(), 40.0), ("bcdef".to_owned(), 30.0)]
    );
    assert_eq!(found.searched, 2);

    let everywhere = setup.find(&owned, COVERT_RARITY, true);
    let used = |id: &str| {
        let mut results = everywhere.results.iter();
        results.any(|result| result.input_ids.iter().any(|input| input == id))
    };
    assert!(used("stored") && !used("locked"));
}

#[test]
fn contracts_with_the_same_profit_rank_cheapest_first() {
    let setup = Setup::new();
    let mut owned: Vec<_> = (0..5)
        .map(|i| setup.own_kind(&format!("st{i}"), COVERT, 0.1, Some(20.0), true))
        .collect();
    owned.extend(setup.coverts().into_iter().take(5));
    let found = setup.find(&owned, COVERT_RARITY, false).results;
    let ranked: Vec<_> = found.iter().map(|r| (r.profit, r.input_cost)).collect();
    assert_eq!(ranked, [(40.0, 50.0), (40.0, 100.0)]);
}

#[test]
fn an_unpriced_input_is_refused_not_listed_and_never_found() {
    let setup = Setup::new();
    let mut owned = setup.ten(BASE, 0.2);
    owned[9] = setup.own("free", BASE, 0.2, None);
    let reason = setup.all(&owned, base_rarity()).unwrap_err();
    assert_eq!(reason, "Some selected skins have no price yet.");
    assert_eq!(setup.listed(&owned, base_rarity()).len(), 9);
    assert!(setup.find(&owned, base_rarity(), true).results.is_empty());

    owned.push(setup.own("paid", BASE, 0.2, Some(1.0)));
    let found = setup.find(&owned, base_rarity(), true).results;
    assert_eq!(found.len(), 1);
    assert!(!found[0].input_ids.contains(&"free".to_owned()));
}

#[test]
fn the_finder_skips_contracts_whose_outcomes_have_no_price() {
    let mut setup = Setup::new();
    let owned = setup.ten(BASE, 0.2);
    assert_eq!(setup.find(&owned, base_rarity(), true).results.len(), 1);
    setup.prices = book_of(&[("Out A", 100.0)], NOW);
    let found = setup.find(&owned, base_rarity(), true);
    assert_eq!((found.results.len(), found.searched), (0, 1));
    // The odds themselves count it as worth nothing.
    assert_eq!(
        setup.all(&owned, base_rarity()).unwrap().expected_value,
        50.0
    );
}

#[test]
fn an_output_float_comes_from_each_inputs_place_in_its_own_range() {
    let setup = Setup::new();
    // (0.43 - 0.06) / (0.8 - 0.06) = 0.5
    let narrow = setup.all(&setup.ten(NARROW, 0.43), base_rarity()).unwrap();
    assert!(close(Some(narrow.average_float), 0.5));
    assert!(close(float_of(&narrow.outcomes, "Out A"), 0.5));
    assert!(close(float_of(&narrow.outcomes, "Out B"), 0.25));
    let full = setup.all(&setup.ten(BASE, 0.2), base_rarity()).unwrap();
    assert!(close(Some(full.average_float), 0.2));
    assert!(close(float_of(&full.outcomes, "Out A"), 0.2));
}

#[test]
fn covert_outcomes_use_the_same_normalised_float() {
    let setup = Setup::new();
    let ids = ["a", "b", "c", "d", "e"].into_iter();
    let owned: Vec<_> = ids
        .map(|id| setup.own(id, NARROW_COVERT, 0.43, Some(10.0)))
        .collect();
    let odds = setup.all(&owned, COVERT_RARITY).unwrap();
    assert_eq!(odds.outcomes.len(), 2);
    assert!(
        odds.outcomes
            .iter()
            .all(|outcome| close(outcome.float, 0.04))
    );
}

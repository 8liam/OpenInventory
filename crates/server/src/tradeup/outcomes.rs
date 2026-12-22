//! What a contract can yield, and how likely each thing is.

use std::collections::HashMap;
use std::sync::Arc;

use indexmap::IndexMap;
use oi_core::items::tradeup_types::TradeUpOutcome;
use oi_core::tradeup::config::{
    DOPPLER_PHASE_WEIGHTS, GAMMA_DOPPLER_NAME, GAMMA_DOPPLER_PHASE_WEIGHTS, SPECIAL_COLOR,
};

use super::TradeUpCandidate;
use crate::items::catalog::{Catalog, SpecialRecord};
use crate::prices::PriceBook;

const VANILLA_SKIN: &str = "Vanilla";
const NAME_SEPARATOR: &str = " | ";
/// Weight of a finish that has no phases.
const WHOLE_FINISH: f64 = 1.0;

/// One knife or glove a case drops, and its chance among them.
type SpecialOdds<'a> = (&'a Arc<SpecialRecord>, f64);

pub(super) struct Outcomes<'a> {
    catalog: &'a Catalog,
    prices: &'a PriceBook,
    /// Odds of the knives and gloves each covert skin leads to, by skin id.
    pools: HashMap<&'a str, Vec<SpecialOdds<'a>>>,
}

fn weight_of_phase(special: &SpecialRecord) -> f64 {
    let weights: &[(&str, f64)] = if special.name.contains(GAMMA_DOPPLER_NAME) {
        &GAMMA_DOPPLER_PHASE_WEIGHTS
    } else {
        &DOPPLER_PHASE_WEIGHTS
    };
    let known = weights
        .iter()
        .find(|(phase, _)| Some(*phase) == special.phase.as_deref());
    known.map_or(WHOLE_FINISH, |(_, weight)| weight.max(WHOLE_FINISH))
}

/// Chance of each knife/glove within one case's pool: every knife (or glove) type is equally
/// likely, then every finish of it (vanilla counts as one), and a Doppler-family finish splits
/// between its phases by their weights.
fn pool_odds(pool: &[Arc<SpecialRecord>]) -> Vec<SpecialOdds<'_>> {
    let mut types: IndexMap<&str, IndexMap<&str, Vec<&Arc<SpecialRecord>>>> = IndexMap::new();
    for special in pool {
        let (kind, finish) = special
            .name
            .split_once(NAME_SEPARATOR)
            .unwrap_or((&special.name, ""));
        let finish = if finish.is_empty() {
            VANILLA_SKIN
        } else {
            finish
        };
        let finishes = types.entry(kind).or_default();
        finishes.entry(finish).or_default().push(special);
    }
    let mut odds: IndexMap<&str, SpecialOdds<'_>> = IndexMap::new();
    for finishes in types.values() {
        let share = 1.0 / types.len() as f64 / finishes.len() as f64;
        for group in finishes.values() {
            let total = group
                .iter()
                .fold(0.0, |sum, special| sum + weight_of_phase(special));
            for special in group {
                let chance = share * (weight_of_phase(special) / total);
                odds.insert(&special.id, (special, chance));
            }
        }
    }
    odds.into_values().collect()
}

/// The listing's name with its phase added, and ` | Vanilla` for an unpainted knife.
fn display_name(name: &str, wear_name: Option<&str>, phase: Option<&str>) -> String {
    let wear_suffix = wear_name
        .map(|wear| format!(" ({wear})"))
        .unwrap_or_default();
    let base = name.strip_suffix(wear_suffix.as_str()).unwrap_or(name);
    let finish = if base.contains(NAME_SEPARATOR) {
        String::new()
    } else {
        format!("{NAME_SEPARATOR}{VANILLA_SKIN}")
    };
    let phase = phase.filter(|phase| !phase.is_empty());
    let phase = phase.map(|phase| format!(" ({phase})")).unwrap_or_default();
    format!("{base}{finish}{phase}{wear_suffix}")
}

impl<'a> Outcomes<'a> {
    pub(super) fn new(catalog: &'a Catalog, prices: &'a PriceBook) -> Self {
        Self {
            catalog,
            prices,
            pools: HashMap::new(),
        }
    }

    pub(super) fn skins(
        &self,
        inputs: &[TradeUpCandidate<'_>],
        next_rarity: &str,
        average_float: f64,
    ) -> Vec<TradeUpOutcome> {
        let is_stat_trak = inputs.first().is_some_and(|input| input.skin.is_stat_trak);
        let mut per_collection: IndexMap<&str, u32> = IndexMap::new();
        for input in inputs {
            if let Some(collection) = input.skin.collections.first() {
                *per_collection.entry(&collection.id).or_default() += 1;
            }
        }
        let mut outcomes = Vec::new();
        let collections = per_collection.len();
        for (collection, count) in per_collection {
            let outputs = self
                .catalog
                .trade_up_outputs(collection, next_rarity, is_stat_trak);
            for output in outputs {
                let (min, max) = output.float_range();
                let float = min + average_float * (max - min);
                let resolved = self.catalog.resolve_wear(output, float).unwrap_or(output);
                let hash = resolved.market_hash_name();
                outcomes.push(TradeUpOutcome {
                    name: resolved.name().to_owned(),
                    image_url: hash.and_then(|hash| self.catalog.skin_image(hash)),
                    rarity_color: resolved.rarity_color().map(str::to_owned),
                    probability: f64::from(count.min(1))
                        / collections as f64
                        / outputs.len() as f64,
                    float: Some(float),
                    wear_name: resolved.wear_name().unwrap_or_default().to_owned(),
                    price: hash.and_then(|hash| self.prices.price(hash)),
                });
            }
        }
        outcomes
    }

    /// Covert to knife/glove: each input spreads its share over its case's knives and gloves.
    pub(super) fn specials(
        &mut self,
        inputs: &[TradeUpCandidate<'a>],
        average_float: f64,
    ) -> Vec<TradeUpOutcome> {
        let is_stat_trak = inputs.first().is_some_and(|input| input.skin.is_stat_trak);
        let mut chances: IndexMap<&str, SpecialOdds<'a>> = IndexMap::new();
        for input in inputs {
            let Some(skin_id) = input.skin.skin_id.as_deref() else {
                continue;
            };
            let catalog = self.catalog;
            let pool = self
                .pools
                .entry(skin_id)
                .or_insert_with(|| pool_odds(catalog.specials_for(skin_id)));
            for (special, odds) in pool {
                let (latest, chance) = chances.entry(&special.id).or_insert((special, 0.0));
                *latest = special;
                *chance += *odds / inputs.len() as f64;
            }
        }
        chances
            .into_values()
            .filter_map(|(special, probability)| {
                let resolved =
                    self.catalog
                        .resolve_special(special, is_stat_trak, average_float)?;
                let range = resolved.min_float.zip(resolved.max_float);
                let hash = &resolved.market_hash_name;
                let phase = special.phase.as_deref();
                Some(TradeUpOutcome {
                    name: display_name(&resolved.name, resolved.wear_name, phase),
                    rarity_color: Some(SPECIAL_COLOR.to_owned()),
                    probability,
                    float: range.map(|(min, max)| min + average_float * (max - min)),
                    wear_name: resolved.wear_name.unwrap_or_default().to_owned(),
                    price: self.prices.phase_price(hash, phase),
                    image_url: resolved.image_url,
                })
            })
            .collect()
    }
}

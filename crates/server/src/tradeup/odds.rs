use std::collections::HashMap;

use oi_core::items::tradeup_types::{Refusable, TradeUpOdds, TradeUpOddsResponse, TradeUpOutcome};
use oi_core::items::types::ItemView;
use oi_core::tradeup::config::COVERT_RARITY;
use serde::Serialize;

use super::outcomes::Outcomes;
use super::{TradeUpCandidate, input_count_for, next_rarity_of};
use crate::items::catalog::Catalog;
use crate::prices::PriceBook;

/// Why a selection has no odds.
mod reason {
    pub const NO_SUCH_TRADE_UP: &str = "This rarity cannot be traded up.";
    pub const NOTHING_SELECTED: &str = "Select skins to see the odds.";
    pub const NO_LONGER_USABLE: &str = "Some selected skins can no longer be used. Reselect them.";
    pub const UNPRICED: &str = "Some selected skins have no price yet.";
    pub const MIXED_STAT_TRAK: &str = "StatTrak and normal skins can't be mixed.";
    pub const NO_OUTCOMES: &str = "No outcome data for these inputs.";
}

fn refuse<T>(reason: impl Into<String>) -> Refusable<T> {
    Refusable::Refused {
        reason: reason.into(),
    }
}

/// `TradeUpCandidates`, written from items that are shared.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CandidateList<'a> {
    pub rarity_id: &'a str,
    pub input_count: u32,
    pub candidates: Vec<&'a ItemView>,
    pub currency: &'a str,
}

/// Every skin of this rarity that can be picked as an input, cheapest first.
pub fn list_trade_up_candidates<'a>(
    candidates: &[TradeUpCandidate<'a>],
    rarity_id: &'a str,
    catalog: &Catalog,
    currency: &'a str,
) -> Refusable<CandidateList<'a>> {
    if next_rarity_of(rarity_id).is_none() {
        return refuse(reason::NO_SUCH_TRADE_UP);
    }
    let mut views: Vec<&ItemView> = candidates
        .iter()
        .filter(|candidate| candidate.is_priced() && candidate.is_eligible(rarity_id, catalog))
        .map(|candidate| candidate.view)
        .collect();
    let price = |view: &ItemView| view.price.unwrap_or(f64::INFINITY);
    views.sort_by(|a, b| price(a).total_cmp(&price(b)));
    Refusable::Ready(CandidateList {
        rarity_id,
        input_count: input_count_for(rarity_id),
        candidates: views,
        currency,
    })
}

/// Odds for the chosen inputs. Each input contributes 1/N to its pool and that share is split
/// evenly across the pool's outcomes: the next-tier skins of its collection, or (for covert) the
/// knives and gloves of its case. Output float = mean of each input's range-normalised float,
/// scaled into the output's float range; `average_float` in the response is that normalised mean.
///
/// Outcomes without a price count as 0 in the expected value (so it is a lower bound); the finder
/// skips such contracts instead.
pub fn compute_trade_up(
    candidates: &[TradeUpCandidate<'_>],
    selected_ids: &[&str],
    rarity_id: &str,
    catalog: &Catalog,
    prices: &PriceBook,
    currency: &str,
) -> TradeUpOddsResponse {
    if next_rarity_of(rarity_id).is_none() {
        return refuse(reason::NO_SUCH_TRADE_UP);
    }
    let input_count = input_count_for(rarity_id);
    if selected_ids.is_empty() {
        return refuse(reason::NOTHING_SELECTED);
    }
    if u32::try_from(selected_ids.len()).map_or(true, |selected| selected > input_count) {
        return refuse(format!("A trade-up takes {input_count} skins."));
    }
    let eligible: HashMap<&str, &TradeUpCandidate<'_>> = candidates
        .iter()
        .filter(|candidate| candidate.is_eligible(rarity_id, catalog))
        .map(|candidate| (candidate.view.id.as_str(), candidate))
        .collect();
    let inputs = selected_ids
        .iter()
        .map(|id| eligible.get(id).copied().copied());
    let Some(inputs) = inputs.collect::<Option<Vec<_>>>() else {
        return refuse(reason::NO_LONGER_USABLE);
    };
    if !inputs.iter().all(TradeUpCandidate::is_priced) {
        return refuse(reason::UNPRICED);
    }
    let mut flags = inputs.iter().map(|input| input.skin.is_stat_trak);
    let is_stat_trak = flags.next();
    if flags.any(|flag| Some(flag) != is_stat_trak) {
        return refuse(reason::MIXED_STAT_TRAK);
    }
    Contracts::new(rarity_id, catalog, prices)
        .and_then(|mut contracts| contracts.odds(&inputs, currency))
        .map_or_else(|| refuse(reason::NO_OUTCOMES), Refusable::Ready)
}

/// Works out contracts of one input rarity. Reuse it for many: it remembers each case's odds.
pub(super) struct Contracts<'a> {
    next_rarity: &'static str,
    /// Covert inputs yield knives and gloves instead of skins.
    is_covert: bool,
    input_count: u32,
    outcomes: Outcomes<'a>,
}

impl<'a> Contracts<'a> {
    pub(super) fn new(
        rarity_id: &str,
        catalog: &'a Catalog,
        prices: &'a PriceBook,
    ) -> Option<Self> {
        Some(Self {
            next_rarity: next_rarity_of(rarity_id)?,
            is_covert: rarity_id == COVERT_RARITY,
            input_count: input_count_for(rarity_id),
            outcomes: Outcomes::new(catalog, prices),
        })
    }

    /// Odds for inputs that are known to be usable together; `None` when nothing can come out.
    pub(super) fn odds(
        &mut self,
        inputs: &[TradeUpCandidate<'a>],
        currency: &str,
    ) -> Option<TradeUpOdds> {
        // The order of these additions is the TypeScript's, so sums come out the same.
        let floats = inputs.iter().map(TradeUpCandidate::normalised_float);
        let average_float = floats.fold(0.0, |sum, float| sum + float) / inputs.len() as f64;
        let input_cost = inputs.iter().fold(0.0, |sum, input| sum + input.cost());
        let mut outcomes = if self.is_covert {
            self.outcomes.specials(inputs, average_float)
        } else {
            self.outcomes.skins(inputs, self.next_rarity, average_float)
        };
        if outcomes.is_empty() {
            return None;
        }
        let worth = |outcome: &TradeUpOutcome| outcome.price.unwrap_or(0.0);
        let expected_value = outcomes.iter().fold(0.0, |sum, outcome| {
            sum + outcome.probability * worth(outcome)
        });
        let chance_to_profit = outcomes
            .iter()
            .filter(|outcome| worth(outcome) > input_cost)
            .fold(0.0, |sum, outcome| sum + outcome.probability);
        outcomes.sort_by(|a, b| {
            let by_chance = b.probability.total_cmp(&a.probability);
            by_chance.then(worth(b).total_cmp(&worth(a)))
        });
        Some(TradeUpOdds {
            input_count: self.input_count,
            selected: u32::try_from(inputs.len()).unwrap_or(u32::MAX),
            chance_to_profit,
            average_float,
            input_cost,
            expected_value,
            outcomes,
            currency: currency.to_owned(),
        })
    }
}

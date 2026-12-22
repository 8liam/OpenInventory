use indexmap::IndexMap;
use oi_core::items::tradeup_types::{
    Refusable, TradeUpFinderOptions, TradeUpFinderResponse, TradeUpFinderResult, TradeUpOdds,
    TradeUpStatTrakFilter,
};
use oi_core::items::types::INVENTORY_LOCATION_ID;
use oi_core::tradeup::config::finder::{CANDIDATE_LIMIT, MAX_CONTRACTS, RESULT_LIMIT};

use super::odds::Contracts;
use super::{TradeUpCandidate, input_count_for};
use crate::items::catalog::Catalog;
use crate::prices::PriceBook;

type Group<'a> = Vec<TradeUpCandidate<'a>>;

/// Contracts to try, by the sorted ids of their inputs. The same inputs met again replace the
/// earlier order but keep its place.
struct Search<'a> {
    input_count: usize,
    contracts: IndexMap<String, Group<'a>>,
}

/// A contract worth showing.
struct Found<'a> {
    inputs: Group<'a>,
    odds: TradeUpOdds,
}

impl Found<'_> {
    fn profit(&self) -> f64 {
        self.odds.expected_value - self.odds.input_cost
    }
}

impl<'a> Search<'a> {
    fn is_full(&self) -> bool {
        self.contracts.len() >= MAX_CONTRACTS
    }

    /// Adds every run of neighbours among the cheapest and among the lowest floats.
    fn add_windows(&mut self, group: &Group<'a>) {
        if self.is_full() {
            return;
        }
        let mut by_price = group.clone();
        by_price.sort_by(|a, b| a.cost().total_cmp(&b.cost()));
        let mut by_float = group.clone();
        let wear = |candidate: &TradeUpCandidate<'_>| candidate.view.wear.unwrap_or(0.0);
        by_float.sort_by(|a, b| wear(a).total_cmp(&wear(b)));
        for mut ordered in [by_price, by_float] {
            ordered.truncate(CANDIDATE_LIMIT);
            for window in ordered.windows(self.input_count) {
                let mut ids: Vec<&str> = window.iter().map(|c| c.view.id.as_str()).collect();
                ids.sort_unstable();
                self.contracts.insert(ids.join(","), window.to_vec());
                if self.is_full() {
                    return;
                }
            }
        }
    }
}

fn group_by<'a, K: std::hash::Hash + Eq>(
    candidates: impl IntoIterator<Item = TradeUpCandidate<'a>>,
    key: impl Fn(&TradeUpCandidate<'a>) -> Option<K>,
) -> IndexMap<K, Group<'a>> {
    let mut groups: IndexMap<K, Group<'a>> = IndexMap::new();
    for candidate in candidates {
        if let Some(key) = key(&candidate) {
            groups.entry(key).or_default().push(candidate);
        }
    }
    groups
}

fn passes(candidate: &TradeUpCandidate<'_>, options: &TradeUpFinderOptions) -> bool {
    let is_reachable = (options.include_storage && candidate.view.price.is_none())
        || candidate.view.location_id == INVENTORY_LOCATION_ID;
    is_reachable
        && match options.stat_trak {
            TradeUpStatTrakFilter::All => true,
            TradeUpStatTrakFilter::Normal => !candidate.skin.is_stat_trak,
            TradeUpStatTrakFilter::StatTrak => candidate.skin.is_stat_trak,
        }
}

/// Searches bounded price, float, and collection cohorts; this is a fast heuristic, not
/// exhaustive.
pub fn find_trade_ups(
    candidates: &[TradeUpCandidate<'_>],
    options: &TradeUpFinderOptions,
    catalog: &Catalog,
    prices: &PriceBook,
    currency: &str,
) -> TradeUpFinderResponse {
    let usable = candidates.iter().copied().filter(|candidate| {
        candidate.is_priced()
            && passes(candidate, options)
            && candidate.is_eligible(&options.rarity_id, catalog)
    });
    let mut search = Search {
        input_count: input_count_for(&options.rarity_id) as usize,
        contracts: IndexMap::new(),
    };
    for cohort in group_by(usable, |candidate| Some(candidate.skin.is_stat_trak)).values() {
        search.add_windows(cohort);
        let by_collection = group_by(cohort.iter().copied(), |candidate| {
            Some(&*candidate.skin.collections.first()?.id)
        });
        for collection in by_collection.values() {
            search.add_windows(collection);
        }
    }

    let searched = u32::try_from(search.contracts.len()).unwrap_or(u32::MAX);
    let mut found = Vec::new();
    if let Some(mut contracts) = Contracts::new(&options.rarity_id, catalog, prices) {
        for inputs in search.contracts.into_values() {
            let odds = contracts.odds(&inputs, currency);
            let priced =
                odds.filter(|odds| odds.outcomes.iter().all(|outcome| outcome.price.is_some()));
            found.extend(priced.map(|odds| Found { inputs, odds }));
        }
    }
    found.sort_by(|a, b| {
        let by_profit = b.profit().total_cmp(&a.profit());
        by_profit.then(a.odds.input_cost.total_cmp(&b.odds.input_cost))
    });
    TradeUpFinderResponse {
        results: found
            .into_iter()
            .take(RESULT_LIMIT)
            .map(to_result)
            .collect(),
        currency: currency.to_owned(),
        searched,
    }
}

fn to_result(mut found: Found<'_>) -> TradeUpFinderResult {
    found.inputs.sort_by(|a, b| a.cost().total_cmp(&b.cost()));
    let inputs = found.inputs.iter().map(|input| input.view);
    TradeUpFinderResult {
        input_ids: inputs.clone().map(|view| view.id.clone()).collect(),
        inputs: inputs.cloned().collect(),
        input_cost: found.odds.input_cost,
        expected_value: found.odds.expected_value,
        profit: found.profit(),
        odds: Refusable::Ready(found.odds),
    }
}

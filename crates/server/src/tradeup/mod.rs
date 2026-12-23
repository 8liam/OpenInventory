//! Trade-up contracts: what can go in, what can come out, and which ones pay.

mod finder;
mod odds;
mod outcomes;
#[cfg(test)]
mod tests;

use oi_core::items::types::ItemView;
use oi_core::tradeup::config::{COVERT_INPUT_COUNT, COVERT_RARITY, INPUT_COUNT, RARITIES};

use crate::items::SharedItems;
use crate::items::catalog::{Catalog, Skin};

pub use finder::find_trade_ups;
pub use odds::{CandidateList, compute_trade_up, list_trade_up_candidates};

/// An owned skin, before it is known whether it can go into a trade-up.
#[derive(Clone, Copy)]
pub struct TradeUpCandidate<'a> {
    pub view: &'a ItemView,
    pub skin: &'a Skin,
}

/// The skins among several accounts' items.
pub fn candidates(parts: &[SharedItems]) -> Vec<TradeUpCandidate<'_>> {
    let items = parts.iter().flat_map(|part| part.iter());
    items
        .filter_map(|item| {
            Some(TradeUpCandidate {
                view: &item.view,
                skin: item.skin.as_deref()?,
            })
        })
        .collect()
}

fn input_count_for(rarity_id: &str) -> u32 {
    if rarity_id == COVERT_RARITY {
        COVERT_INPUT_COUNT
    } else {
        INPUT_COUNT
    }
}

/// The tier a trade-up of this rarity yields; covert yields knives and gloves (no skin tier).
fn next_rarity_of(rarity_id: &str) -> Option<&'static str> {
    if rarity_id == COVERT_RARITY {
        return Some(COVERT_RARITY);
    }
    let mut tiers = RARITIES.iter().skip_while(|tier| tier.id != rarity_id);
    tiers.nth(1).map(|tier| tier.id)
}

impl TradeUpCandidate<'_> {
    /// Whether the skin can go into a trade-up of this rarity (covert needs a knife/glove pool).
    fn is_eligible(&self, rarity_id: &str, catalog: &Catalog) -> bool {
        if self.skin.rarity_id() != rarity_id || self.skin.is_souvenir {
            return false;
        }
        if self.view.wear.is_none() || self.view.tradable_after.is_some() {
            return false;
        }
        let skin_id = self.skin.skin_id.as_deref();
        rarity_id != COVERT_RARITY || skin_id.is_some_and(|id| !catalog.specials_for(id).is_empty())
    }

    /// Unpriced inputs would look free, so they can't take part in a trade-up.
    fn is_priced(&self) -> bool {
        self.view.price.is_some()
    }

    fn cost(&self) -> f64 {
        self.view.price.unwrap_or(0.0)
    }

    /// The input's float scaled into its own skin's range, as the game does.
    fn normalised_float(&self) -> f64 {
        let (min, max) = self.skin.float_range();
        let span = max - min;
        if span <= 0.0 {
            return 0.0;
        }
        ((self.view.wear.unwrap_or(0.0) - min) / span).clamp(0.0, 1.0)
    }
}

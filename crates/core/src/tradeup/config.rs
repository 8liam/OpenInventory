//! Trade-up rules (`TRADE_UP`, `TRADE_UP_FINDER` and `WEAR_BANDS` of `storage.config.ts`).

use crate::items::tradeup_types::TradeUpStatTrakFilter;

/// Bounds of the profitable-contract search.
pub mod finder {
    use super::TradeUpStatTrakFilter;

    pub const DEFAULT_STAT_TRAK_FILTER: TradeUpStatTrakFilter = TradeUpStatTrakFilter::All;
    pub const CANDIDATE_LIMIT: usize = 40;
    pub const RESULT_LIMIT: usize = 20;
    pub const MAX_CONTRACTS: usize = 500;
}

pub const INPUT_COUNT: u32 = 10;
/// Covert skins trade up to a knife or glove, five at a time.
pub const COVERT_RARITY: &str = "rarity_ancient_weapon";
pub const COVERT_INPUT_COUNT: u32 = 5;
/// Colour of a knife/glove outcome (same gold as the case-opening list).
pub const SPECIAL_COLOR: &str = "#d4af37";

/// A Doppler phase and its share of the finish.
pub type PhaseWeight = (&'static str, f64);

/// Odds of each phase within a Doppler finish (the finish itself is one equal share of its knife).
/// Fitted to a reference trade-up calculator's output.
pub const DOPPLER_PHASE_WEIGHTS: [PhaseWeight; 7] = [
    ("Phase 1", 0.2),
    ("Phase 2", 0.2),
    ("Phase 3", 0.2),
    ("Phase 4", 0.2),
    ("Ruby", 0.09),
    ("Sapphire", 0.09),
    ("Black Pearl", 0.02),
];
/// [`DOPPLER_PHASE_WEIGHTS`] for Gamma Doppler.
pub const GAMMA_DOPPLER_PHASE_WEIGHTS: [PhaseWeight; 5] = [
    ("Phase 1", 0.23),
    ("Phase 2", 0.23),
    ("Phase 3", 0.23),
    ("Phase 4", 0.23),
    ("Emerald", 0.08),
];
pub const GAMMA_DOPPLER_NAME: &str = "Gamma Doppler";

pub const DEFAULT_INPUT_RARITY: &str = "rarity_rare_weapon";

/// A weapon tier: its id and in-game colour, as the item data reports them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WeaponRarity {
    pub id: &'static str,
    pub color: &'static str,
}

/// Weapon tiers, lowest first; each trades up to the next.
pub const RARITIES: [WeaponRarity; 6] = [
    WeaponRarity {
        id: "rarity_common_weapon",
        color: "#b0c3d9",
    },
    WeaponRarity {
        id: "rarity_uncommon_weapon",
        color: "#5e98d9",
    },
    WeaponRarity {
        id: "rarity_rare_weapon",
        color: "#4b69ff",
    },
    WeaponRarity {
        id: "rarity_mythical_weapon",
        color: "#8847ff",
    },
    WeaponRarity {
        id: "rarity_legendary_weapon",
        color: "#d32ce6",
    },
    WeaponRarity {
        id: COVERT_RARITY,
        color: "#eb4b4b",
    },
];

/// The exterior name of floats below `max`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OutcomeWear {
    pub name: &'static str,
    pub max: f64,
}

/// The band any float beyond the others falls into.
pub const WORST_WEAR_BAND: OutcomeWear = OutcomeWear {
    name: "Battle-Scarred",
    max: 1.0001,
};

pub const WEAR_BANDS: [OutcomeWear; 5] = [
    OutcomeWear {
        name: "Factory New",
        max: 0.07,
    },
    OutcomeWear {
        name: "Minimal Wear",
        max: 0.15,
    },
    OutcomeWear {
        name: "Field-Tested",
        max: 0.38,
    },
    OutcomeWear {
        name: "Well-Worn",
        max: 0.45,
    },
    WORST_WEAR_BAND,
];

use super::float_bar_types::{WearBand, WearBandId};

pub const FLOAT_SCALE_MIN: f64 = 0.0;
pub const FLOAT_SCALE_MAX: f64 = 1.0;

/// The highest band, which any float past the others' bounds falls into.
pub const LAST_WEAR_BAND: WearBand = WearBand {
    id: WearBandId::BattleScarred,
    label: "Battle-Scarred",
    short: "BS",
    min: 0.45,
    max: 1.0,
};

/// The standard CS wear bands. Bounds are lower-inclusive; the last band also includes its upper
/// bound.
pub const WEAR_BANDS: [WearBand; 5] = [
    WearBand {
        id: WearBandId::FactoryNew,
        label: "Factory New",
        short: "FN",
        min: 0.0,
        max: 0.07,
    },
    WearBand {
        id: WearBandId::MinimalWear,
        label: "Minimal Wear",
        short: "MW",
        min: 0.07,
        max: 0.15,
    },
    WearBand {
        id: WearBandId::FieldTested,
        label: "Field-Tested",
        short: "FT",
        min: 0.15,
        max: 0.38,
    },
    WearBand {
        id: WearBandId::WellWorn,
        label: "Well-Worn",
        short: "WW",
        min: 0.38,
        max: 0.45,
    },
    LAST_WEAR_BAND,
];

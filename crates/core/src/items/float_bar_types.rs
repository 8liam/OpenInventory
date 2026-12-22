use crate::utils::string_enum;

string_enum! {
    pub enum WearBandId {
        FactoryNew = "fn",
        MinimalWear = "mw",
        FieldTested = "ft",
        WellWorn = "ww",
        BattleScarred = "bs",
    }
}

/// A named stretch of the float scale.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WearBand {
    pub id: WearBandId,
    pub label: &'static str,
    pub short: &'static str,
    pub min: f64,
    pub max: f64,
}

/// A span on the float scale, as percentages of the bar's width.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BarSpan {
    pub start: f64,
    pub end: f64,
}

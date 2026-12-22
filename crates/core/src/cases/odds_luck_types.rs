use crate::utils::string_enum;

string_enum! {
    /// Where a tier's count sits against the odds: inside the normal range, or unusually low/high.
    pub enum LuckStatus {
        Low = "low",
        Normal = "normal",
        High = "high",
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OddsLuck {
    /// Pulls the published odds predict over this many openings.
    pub expected: f64,
    /// Distance from the expected count in standard deviations; negative means fewer than expected.
    pub deviation: f64,
    /// Position on the chart axis, 0 (far left) to 100 (far right), clamped.
    pub position: f64,
    pub status: LuckStatus,
}

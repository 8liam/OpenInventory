//! The views and wording of the trade-up page.

use crate::utils::string_enum;

string_enum! {
    /// The page's two views.
    pub enum TradeUpView {
        TradeUp = "tradeup",
        Finder = "finder",
    }
}

impl TradeUpView {
    pub const fn label(self) -> &'static str {
        match self {
            Self::TradeUp => "Trade-up",
            Self::Finder => "EV finder",
        }
    }
}

pub mod labels {
    pub const BEST: &str = "Best case";
    pub const WORST: &str = "Worst case";
    pub const OPEN: &str = "Open in Trade-up";
    pub const CONTRACT: &str = "Contract";
    pub const ROI: &str = "ROI";
    pub const ODDS: &str = "Odds";
    pub const PRICE: &str = "Price";
    pub const PROFIT: &str = "Profit / loss";
    pub const INPUTS: &str = "Inputs";
    pub const OUTCOMES: &str = "Outcomes";
    pub const NO_MATCHES: &str = "No items match";
    pub const SEPARATOR: &str = " · ";
}

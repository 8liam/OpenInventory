use oi_core::items::tradeup_types::TradeUpStatTrakFilter;

pub const TITLE: &str = "Find best EV contracts";
pub const STAT_TRAK_LABEL: &str = "StatTrak";
pub const INCLUDE_STORAGE: &str = "Include storage unit items";
pub const SELECT_WIDTH: &str = "w-40";

pub const fn stat_trak_text(filter: TradeUpStatTrakFilter) -> &'static str {
    match filter {
        TradeUpStatTrakFilter::All => "Include all",
        TradeUpStatTrakFilter::Normal => "Normal only",
        TradeUpStatTrakFilter::StatTrak => "StatTrak only",
    }
}

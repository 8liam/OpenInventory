strings! {
    TITLE = "Dashboard";
    TOTAL_VALUE = "Total value";
    INVENTORY = "Inventory";
    STORAGE = "Storage units";
    ITEMS = "Items";
    CHARMS = "Charms";
    CHARMS_DETAIL = "not in total";
    HISTORY_TITLE = "Value over time";
    HISTORY_EMPTY = "History builds up as OpenInventory records an hourly snapshot while it runs. Check back later.";
    BREAKDOWN_TITLE = "Breakdown";
    OTHER_LABEL = "Other";
    HOLDINGS_TITLE = "Top holdings";
    INSIGHTS_TITLE = "Insights";
    UNITS_LOADING = "Loading storage units";
    UNITS_PARTIAL = "Some storage units are still loading; totals will rise as they finish.";
}

pub fn prices_from(source: &str) -> String {
    format!("Prices from {source}")
}

pub fn prices_updated(when: &str, source: &str) -> String {
    format!("Prices updated {when} from {source}")
}

pub mod change {
    strings! {
        DAY = "24h";
        WEEK = "7d";
        MONTH = "30d";
    }
}

pub mod holdings_columns {
    strings! {
        ITEM = "Item";
        QTY = "Qty";
        UNIT = "Each";
        TOTAL = "Total";
    }
}

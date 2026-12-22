//! Copy for the app shell and the small shared pieces.

pub mod brand {
    strings! {
        NAME = "OpenInventory";
        TAGLINE = "Self-hosted CS2 inventory and storage unit tracker";
    }
}

pub mod common {
    strings! {
        LOADING = "Loading…";
        EMPTY = "—";
        REFRESH = "Refresh";
        REFRESHING = "Refreshing…";
        SEARCH_PLACEHOLDER = "Search items";
    }
}

pub mod sign_in {
    strings! {
        TITLE = "Connect your Steam account";
        BODY = "Scan the code with the Steam mobile app. OpenInventory opens a CS2 session to read your inventory and storage units. It never lists or trades anything, and only moves items, renames storage units or activates a Terminal when you ask it to.";
        BUTTON = "Show QR code";
        WAITING = "Waiting for approval in the Steam app…";
        QR_LABEL = "Steam sign-in QR code. Scan it with the Steam mobile app.";
        FOOTNOTE = "If CS2 is running on another device, OpenInventory waits until it closes. Launching CS2 later asks Steam to end OpenInventory's session.";
    }
}

pub mod nav {
    strings! {
        DASHBOARD = "Dashboard";
        ITEMS = "Items";
        STORAGE = "Storage";
        CASES = "Cases";
        TERMINALS = "Terminals";
        TRADEUP = "Trade-up";
        WATCHLIST = "Watchlist";
        SETTINGS = "Settings";
    }
}

pub mod highlight {
    strings! {
        PLAY = "Play highlight";
        CLOSE = "Close";
        UNSUPPORTED = "This video can't be played.";
    }
}

pub mod account {
    strings! {
        SIGN_OUT = "Sign out";
        FALLBACK_NAME = "Steam account";
    }
}

pub mod refresh {
    use std::borrow::Borrow;

    strings! {
        ALL_ACCOUNTS = "all accounts";
    }

    pub fn failed<S: Borrow<str>>(failures: &[S]) -> String {
        format!("Refresh failed. {}", failures.join(" "))
    }

    pub fn skipped(count: usize) -> String {
        let accounts = if count == 1 {
            "account isn't"
        } else {
            "accounts aren't"
        };
        format!("{count} {accounts} connected and will be skipped.")
    }

    pub fn scope(label: &str) -> String {
        format!("Covers: {label}")
    }

    pub fn aria_for(label: &str) -> String {
        format!("Refresh {label}")
    }
}

pub mod item_grid_card {
    strings! {
        CHARMS_VALUE_PREFIX = "+ ";
        CHARMS_VALUE_TITLE = "Market value of the attached charms, not included in the price";
    }
}

pub mod item_columns {
    strings! {
        ITEM = "Item";
        LOCATION = "Location";
        TYPE = "Type";
        FLOAT = "Float";
        PRICE = "Price";
    }
}

pub mod insights {
    strings! {
        LOWEST_FLOATS = "Lowest floats";
        HIGHEST_FLOATS = "Highest floats";
        STACKS = "Stacks";
        EMPTY = "Nothing to show yet.";
    }
}

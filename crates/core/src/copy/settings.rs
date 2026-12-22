strings! {
    TITLE = "Settings";
    DESCRIPTION = "Stored in this browser.";
    NAV_LABEL = "Settings categories";
}

pub mod tabs {
    strings! {
        APPEARANCE = "Appearance";
        ITEMS = "Items";
        PRICING = "Pricing";
        ACCOUNTS = "Accounts";
        DATA = "Data";
    }
}

pub mod appearance {
    strings! {
        COLOR_SCHEME = "Colour scheme";
        PALETTE = "Theme";
    }

    pub mod color_schemes {
        strings! {
            SYSTEM = "System";
            LIGHT = "Light";
            DARK = "Dark";
        }
    }
}

pub mod items {
    strings! {
        TITLE = "Items";
        DEFAULT_VIEW = "Default view";
        DEFAULT_VIEW_HINT = "How Items and Storage lay out your skins.";
        DEFAULT_SORT = "Default card sort";
        DEFAULT_SORT_HINT = "The order the card view starts in.";
        FLOAT_TITLE = "Highlights";
        FLOAT = "Float highlights";
        FLOAT_HINT = "How close to a skin's lowest or highest float counts as notable.";
        FLOAT_OFF = "Off";
    }

    pub mod views {
        strings! {
            LIST = "List";
            GRID = "Cards";
        }
    }

    pub fn float_percent(percent: &str) -> String {
        format!("{percent}%")
    }
}

pub mod pricing {
    strings! {
        TITLE = "Pricing";
        CURRENCY = "Display currency";
        CURRENCY_HINT = "Prices are converted to this currency.";
        MARKETPLACE = "Default marketplace";
        MARKETPLACE_HINT = "Prices come from CSGOTrader's hourly marketplace feeds and are converted to your currency. History is kept separately per marketplace.";
    }
}

pub mod marketplaces {
    use crate::settings::config::Marketplace;

    strings! {
        SKINPORT = "Skinport";
        STEAM = "Steam Market (24h average)";
        BUFF163 = "Buff163";
        CSFLOAT = "CSFloat";
        CSMONEY = "CS.MONEY";
        YOUPIN = "Youpin898";
        LISSKINS = "LIS-SKINS";
    }

    pub const fn name(marketplace: Marketplace) -> &'static str {
        match marketplace {
            Marketplace::Skinport => SKINPORT,
            Marketplace::Steam => STEAM,
            Marketplace::Buff163 => BUFF163,
            Marketplace::Csfloat => CSFLOAT,
            Marketplace::Csmoney => CSMONEY,
            Marketplace::Youpin => YOUPIN,
            Marketplace::Lisskins => LISSKINS,
        }
    }
}

pub mod accounts {
    strings! {
        TITLE = "Steam accounts";
    }
}

pub mod data {
    strings! {
        TITLE = "Data";
        REFRESH_TITLE = "Refresh prices and units";
        REFRESH_BODY = "OpenInventory caches item data, prices, storage unit contents and value history in a local SQLite database.";
        REFRESH_DATA = "Refresh prices and units";
        RESET_TITLE = "Preferences";
        RESET = "Reset preferences";
        RESET_BODY = "Puts every setting on this page back to its default.";
        RESET_BUTTON = "Reset";
        RESET_DIALOG_TITLE = "Reset all preferences?";
        RESET_WARNING = "This restores the defaults for this browser.";
        RESET_CHECKBOX = "I understand my preferences will be reset";
        RESET_CONFIRM = "Reset preferences";
        RESET_WORKING = "Resetting…";
        RESET_CANCEL = "Cancel";
    }

    pub const RESET_EFFECTS: [&str; 2] = [
        "Currency, marketplace, colour scheme, theme, default view, default sort and float highlights go back to their defaults.",
        "Accounts, prices and history are not touched.",
    ];
}

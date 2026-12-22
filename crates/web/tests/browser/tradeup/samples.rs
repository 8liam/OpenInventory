//! The data of `tools/goldens/tradeup.cases.tsx`.

use oi_core::items::tradeup_types::{TradeUpOdds, TradeUpOutcome};
use oi_core::items::types::{ItemBase, ItemListing, ItemView};

pub const GOLDEN: &str = include_str!("../../../../../fixtures/golden/dom/tradeup.json");

/// `makeItem` of `test/fixtures.ts`.
pub fn make_item(id: &str, name: &str) -> ItemView {
    let base = ItemBase {
        id: id.to_owned(),
        name: name.to_owned(),
        market_hash_name: Some("AK-47 | Redline (Field-Tested)".to_owned()),
        image_url: None,
        rarity_color: Some("#eb4b4b".to_owned()),
        rarity_name: Some("Classified".to_owned()),
        category: "Rifle".to_owned(),
        custom_name: None,
        wear: Some(0.2),
        paint_seed: None,
        paint_index: None,
        min_wear: None,
        max_wear: None,
        wear_name: Some("Field-Tested".to_owned()),
        is_stat_trak: false,
        is_souvenir: false,
        stickers: Vec::new(),
        charms: Vec::new(),
        pattern: None,
        terminal: None,
        video_url: None,
        tradable_after: None,
    };
    let listing = ItemListing {
        price: Some(12.5),
        location_id: "inventory".to_owned(),
        location_name: "Inventory".to_owned(),
        collections: Vec::new(),
        account_id: "76561198000000001".to_owned(),
        note: None,
        inspect_link: None,
    };
    ItemView::new(base, listing)
}

pub fn redline() -> ItemView {
    ItemView {
        collections: vec!["The Phoenix Collection".to_owned()],
        ..make_item("a", "AK-47 | Redline")
    }
}

pub fn fade() -> ItemView {
    ItemView {
        market_hash_name: None,
        rarity_color: None,
        rarity_name: None,
        wear: None,
        wear_name: None,
        price: None,
        location_name: "Unit A".to_owned(),
        collections: vec!["The Assault Collection".to_owned()],
        ..make_item("b", "Glock-18 | Fade")
    }
}

pub fn stat_trak() -> ItemView {
    ItemView {
        is_stat_trak: true,
        ..make_item("c", "AWP | Asiimov")
    }
}

pub fn howl() -> TradeUpOutcome {
    TradeUpOutcome {
        name: "M4A4 | Howl".to_owned(),
        image_url: Some("https://images.test/howl.png".to_owned()),
        rarity_color: Some("#eb4b4b".to_owned()),
        probability: 0.75,
        float: Some(0.1),
        wear_name: "Minimal Wear".to_owned(),
        price: Some(40.0),
    }
}

pub fn asiimov() -> TradeUpOutcome {
    TradeUpOutcome {
        name: "AWP | Asiimov".to_owned(),
        image_url: None,
        rarity_color: None,
        probability: 0.0005,
        price: Some(4.5),
        ..howl()
    }
}

pub fn unpriced() -> TradeUpOutcome {
    TradeUpOutcome {
        name: "Karambit".to_owned(),
        probability: 0.2495,
        price: None,
        ..howl()
    }
}

pub fn odds(outcomes: Vec<TradeUpOutcome>) -> TradeUpOdds {
    TradeUpOdds {
        input_count: 10,
        selected: 10,
        chance_to_profit: 0.4,
        average_float: 0.2,
        input_cost: 20.0,
        expected_value: 25.5,
        outcomes,
        currency: "USD".to_owned(),
    }
}

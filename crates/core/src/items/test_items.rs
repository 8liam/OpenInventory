//! Items for this crate's unit tests.

use super::types::{CharmView, ItemView, StickerView};

pub fn item() -> ItemView {
    ItemView {
        id: "item".to_owned(),
        name: "AK-47 | Case Hardened".to_owned(),
        market_hash_name: Some("AK-47 | Case Hardened (Factory New)".to_owned()),
        image_url: None,
        rarity_color: None,
        rarity_name: None,
        category: "Rifle".to_owned(),
        custom_name: None,
        wear: None,
        paint_seed: None,
        paint_index: None,
        min_wear: None,
        max_wear: None,
        wear_name: None,
        is_stat_trak: false,
        is_souvenir: false,
        stickers: Vec::new(),
        charms: Vec::new(),
        pattern: None,
        terminal: None,
        video_url: None,
        tradable_after: None,
        price: Some(100.0),
        location_id: "inventory".to_owned(),
        location_name: "Inventory".to_owned(),
        collections: Vec::new(),
        account_id: "1".to_owned(),
        note: None,
        inspect_link: None,
    }
}

/// A sticker listed on the market under its own name.
pub fn sticker(name: &str, price: Option<f64>) -> StickerView {
    StickerView {
        name: name.to_owned(),
        image_url: None,
        market_hash_name: Some(name.to_owned()),
        price,
    }
}

/// A charm listed on the market under its own name.
pub fn charm(name: &str, price: Option<f64>) -> CharmView {
    CharmView {
        name: name.to_owned(),
        image_url: None,
        pattern: None,
        video_url: None,
        market_hash_name: Some(name.to_owned()),
        price,
    }
}

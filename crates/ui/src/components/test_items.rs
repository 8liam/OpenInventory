//! Items for tests. The headless tests read this file too.

use oi_core::items::types::ItemView;

/// A rifle in the inventory of account 1, with nothing on it and no price.
pub fn test_item(id: &str, name: &str) -> ItemView {
    ItemView {
        id: id.to_owned(),
        name: name.to_owned(),
        market_hash_name: None,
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
        price: None,
        location_id: "inventory".to_owned(),
        location_name: "Inventory".to_owned(),
        collections: Vec::new(),
        account_id: "1".to_owned(),
        note: None,
        inspect_link: None,
    }
}

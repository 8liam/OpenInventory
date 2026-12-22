//! One inventory item as the API sends it. Fields are in the order the server writes them.
//!
//! The four fields TypeScript marks both optional and nullable (`paintSeed`, `paintIndex`,
//! `minWear`, `maxWear`) are read whether absent or `null` and always written, as the server does.

use serde::{Deserialize, Serialize};

use crate::utils::js_number;

/// Location id of the loose inventory; every other location is a storage unit's id.
pub const INVENTORY_LOCATION_ID: &str = "inventory";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StickerView {
    pub name: String,
    pub image_url: Option<String>,
    /// Market listing name used to price the sticker, when it has one.
    pub market_hash_name: Option<String>,
    /// What the sticker sells for on its own, in the chosen currency; `None` when unpriced.
    #[serde(serialize_with = "js_number::serialize_option")]
    pub price: Option<f64>,
}

/// A charm attached to a weapon (or, for a loose charm, the charm itself).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CharmView {
    pub name: String,
    pub image_url: Option<String>,
    /// The charm's pattern seed, when the GC reports one.
    pub pattern: Option<u32>,
    /// Highlight reel of a souvenir charm, when it has one.
    pub video_url: Option<String>,
    /// Market listing name used to price the charm, when it has one.
    pub market_hash_name: Option<String>,
    /// What the charm sells for on its own, in the chosen currency; `None` when unpriced.
    #[serde(serialize_with = "js_number::serialize_option")]
    pub price: Option<f64>,
}

/// The state of a Terminal (the CS2 case system): sealed, or activated and counting down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalView {
    pub is_active: bool,
    /// Epoch ms at which an active terminal runs out.
    pub expires_at: Option<i64>,
    /// True once the Terminal is showing its last offer; there is no next one.
    pub is_final_offer: bool,
}

/// Declares a struct with every [`ItemBase`] field, optionally followed by fields of its own.
///
/// `#[serde(flatten)]` would say the same with less code, but it buffers each item twice when
/// parsing, and an inventory response holds thousands. With `from Extra { .. }` the added fields
/// also become a struct `Extra`, and `new(base, extra)` joins the two.
macro_rules! item_struct {
    ($(#[$meta:meta])* $name:ident) => {
        item_struct!(@define [$(#[$meta])*] $name {});
    };
    (
        $(#[$meta:meta])* $name:ident from $(#[$extra_meta:meta])* $extra:ident {
            $( $(#[$field_meta:meta])* $field:ident : $ty:ty, )+
        }
    ) => {
        item_struct!(@define [$(#[$meta])*] $name { $( $(#[$field_meta])* $field: $ty, )+ });

        $(#[$extra_meta])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $extra { $( pub $field: $ty, )+ }

        impl $name {
            pub fn new(base: ItemBase, extra: $extra) -> Self {
                Self {
                    id: base.id,
                    name: base.name,
                    market_hash_name: base.market_hash_name,
                    image_url: base.image_url,
                    rarity_color: base.rarity_color,
                    rarity_name: base.rarity_name,
                    category: base.category,
                    custom_name: base.custom_name,
                    wear: base.wear,
                    paint_seed: base.paint_seed,
                    paint_index: base.paint_index,
                    min_wear: base.min_wear,
                    max_wear: base.max_wear,
                    wear_name: base.wear_name,
                    is_stat_trak: base.is_stat_trak,
                    is_souvenir: base.is_souvenir,
                    stickers: base.stickers,
                    charms: base.charms,
                    pattern: base.pattern,
                    terminal: base.terminal,
                    video_url: base.video_url,
                    tradable_after: base.tradable_after,
                    $( $field: extra.$field, )+
                }
            }
        }
    };
    (@define [$(#[$meta:meta])*] $name:ident {
        $( $(#[$field_meta:meta])* $field:ident : $ty:ty, )*
    }) => {
        $(#[$meta])*
        #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
        #[serde(rename_all = "camelCase")]
        pub struct $name {
            pub id: String,
            pub name: String,
            pub market_hash_name: Option<String>,
            pub image_url: Option<String>,
            pub rarity_color: Option<String>,
            pub rarity_name: Option<String>,
            pub category: String,
            pub custom_name: Option<String>,
            #[serde(serialize_with = "js_number::serialize_option")]
            pub wear: Option<f64>,
            /// Paint seed for weapon finishes; charm seeds remain on `pattern`.
            pub paint_seed: Option<u32>,
            /// Paint kit id; tells Doppler and Gamma Doppler phases apart, since they share a
            /// catalog name.
            pub paint_index: Option<u32>,
            /// Paint wear bounds from the skin catalog, when the item resolves to a skin.
            #[serde(serialize_with = "js_number::serialize_option")]
            pub min_wear: Option<f64>,
            #[serde(serialize_with = "js_number::serialize_option")]
            pub max_wear: Option<f64>,
            pub wear_name: Option<String>,
            pub is_stat_trak: bool,
            pub is_souvenir: bool,
            pub stickers: Vec<StickerView>,
            pub charms: Vec<CharmView>,
            /// Pattern seed of a loose charm; attached charms carry theirs in `charms`.
            pub pattern: Option<u32>,
            /// Set for Terminals only.
            pub terminal: Option<TerminalView>,
            /// Highlight reel of a loose souvenir charm.
            pub video_url: Option<String>,
            /// Epoch ms until which the item is trade-locked, if still locked.
            pub tradable_after: Option<i64>,
            $( $(#[$field_meta])* pub $field: $ty, )*
        }
    };
}

item_struct! {
    /// Decoded from a raw Game Coordinator item; independent of where it lives or its price.
    ItemBase
}

item_struct! {
    /// An item an active Terminal is offering, with its price in Terminal points.
    TerminalOffer from
    /// What an offer adds to the item offered.
    OfferTerms {
        /// What the Terminal charges for the offer, in US cents.
        purchase_cost: Option<u32>,
        /// Lowest listing in the requested currency, or `None` when unpriced.
        #[serde(serialize_with = "js_number::serialize_option")]
        price: Option<f64>,
    }
}

item_struct! {
    /// One inventory/storage-unit item with its location and market value.
    ItemView from
    /// What owning an item adds to it: where it is, whose it is and what it sells for.
    ItemListing {
        /// Lowest listing in the requested currency, or `None` when unpriced.
        #[serde(serialize_with = "js_number::serialize_option")]
        price: Option<f64>,
        location_id: String,
        location_name: String,
        /// Names of the collections a skin belongs to; empty for anything that is not a skin.
        collections: Vec<String>,
        /// SteamID of the account that holds the item. Location ids are only unique within an
        /// account.
        account_id: String,
        /// The user's own free-text note on this item, or `None` when there is none.
        note: Option<String>,
        /// `steam://` link that opens the item in the game's inspect screen; `None` when it has
        /// nothing to inspect.
        inspect_link: Option<String>,
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TerminalOfferResponse {
    /// Newest first: the first entry is the offer currently on the table.
    pub offers: Vec<TerminalOffer>,
    pub is_final_offer: bool,
    pub currency: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InventoryResponse {
    pub items: Vec<ItemView>,
    pub currency: String,
    pub price_updated_at: Option<i64>,
}

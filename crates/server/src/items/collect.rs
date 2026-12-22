//! Every item an account holds, decoded and priced.

use std::collections::HashMap;
use std::sync::Arc;

use oi_core::items::types::{INVENTORY_LOCATION_ID, ItemListing, ItemView};
use oi_steam::GcItem;

use super::catalog::{Catalog, DescribedItem, Skin};
use super::inspect_link::build_inspect_link;
use crate::prices::PriceBook;

pub const INVENTORY_LOCATION_NAME: &str = "Inventory";

/// A loaded storage unit.
#[derive(Clone, Debug, PartialEq)]
pub struct UnitContents {
    pub id: String,
    pub name: String,
    pub items: Vec<Arc<GcItem>>,
}

/// What an account holds at one moment.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Holdings {
    pub steam_id: String,
    /// The account's snapshot revision when these were read.
    pub revision: u64,
    /// Loose inventory items (storage units and their contents excluded).
    pub inventory: Vec<Arc<GcItem>>,
    /// Contents of every loaded unit.
    pub units: Vec<UnitContents>,
}

#[derive(Clone, Debug)]
pub struct CollectedItem {
    pub view: ItemView,
    /// The skin the item resolved to, for trade-ups.
    pub skin: Option<Arc<Skin>>,
}

pub(super) struct Collector<'a> {
    pub catalog: &'a Catalog,
    pub book: &'a PriceBook,
    pub notes: &'a HashMap<String, String>,
    pub now_ms: i64,
}

impl Collector<'_> {
    pub(super) fn collect(&self, holdings: &Holdings) -> Vec<CollectedItem> {
        let loose = holdings
            .inventory
            .iter()
            .map(|raw| (raw, INVENTORY_LOCATION_ID, INVENTORY_LOCATION_NAME));
        let stored = holdings.units.iter().flat_map(|unit| {
            let items = unit.items.iter();
            items.map(|raw| (raw, unit.id.as_str(), unit.name.as_str()))
        });
        loose
            .chain(stored)
            .map(|(raw, location_id, location_name)| {
                self.collect_one(raw, &holdings.steam_id, location_id, location_name)
            })
            .collect()
    }

    fn collect_one(
        &self,
        raw: &GcItem,
        account_id: &str,
        location_id: &str,
        location_name: &str,
    ) -> CollectedItem {
        let DescribedItem { mut view, skin } = self.catalog.describe(raw, self.now_ms);
        for sticker in &mut view.stickers {
            sticker.price = self.price_of(sticker.market_hash_name.as_deref());
        }
        for charm in &mut view.charms {
            charm.price = self.price_of(charm.market_hash_name.as_deref());
        }
        let collections = skin.iter().flat_map(|skin| &skin.collections);
        let listing = ItemListing {
            price: self.price_of(view.market_hash_name.as_deref()),
            location_id: location_id.to_owned(),
            location_name: location_name.to_owned(),
            collections: collections.map(|c| (*c.name).to_owned()).collect(),
            account_id: account_id.to_owned(),
            note: self.notes.get(&view.id).cloned(),
            inspect_link: build_inspect_link(raw, account_id),
        };
        CollectedItem {
            view: ItemView::new(view, listing),
            skin,
        }
    }

    fn price_of(&self, market_hash_name: Option<&str>) -> Option<f64> {
        self.book.price(market_hash_name?)
    }
}

//! Every item an account holds, decoded and priced.

use std::collections::HashMap;
use std::iter;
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

/// An item as Steam sent it, and where it is.
#[derive(Clone, Copy)]
struct Placed<'a> {
    raw: &'a Arc<GcItem>,
    location_id: &'a str,
    location_name: &'a str,
}

impl Holdings {
    /// The loose items, then those of each unit. Collected items are in the same order.
    fn placed(&self) -> impl Iterator<Item = Placed<'_>> {
        let loose = self.inventory.iter().map(|raw| Placed {
            raw,
            location_id: INVENTORY_LOCATION_ID,
            location_name: INVENTORY_LOCATION_NAME,
        });
        let stored = self.units.iter().flat_map(|unit| {
            unit.items.iter().map(|raw| Placed {
                raw,
                location_id: &unit.id,
                location_name: &unit.name,
            })
        });
        loose.chain(stored)
    }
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

/// What was collected before, by the address of the raw item. The holdings keep their items alive,
/// so an address can't have been reused.
pub(super) struct Known<'a>(HashMap<*const GcItem, &'a Arc<CollectedItem>>);

impl<'a> Known<'a> {
    pub(super) fn none() -> Self {
        Self(HashMap::new())
    }

    /// `items` were collected from `holdings`.
    pub(super) fn new(holdings: &'a Holdings, items: &'a [Arc<CollectedItem>]) -> Self {
        let raw = holdings.placed().map(|placed| Arc::as_ptr(placed.raw));
        Self(iter::zip(raw, items).collect())
    }
}

impl Collector<'_> {
    /// Takes over what is `known` and the same as before. Moving one item of ten thousand must not
    /// mean decoding the others again. The catalog and the prices have to be the ones `known` was
    /// made with, and its time not after this one's.
    pub(super) fn collect(
        &self,
        holdings: &Holdings,
        known: &Known<'_>,
    ) -> Vec<Arc<CollectedItem>> {
        let items = holdings.placed().map(|placed| {
            let before = known.0.get(&Arc::as_ptr(placed.raw));
            match before.filter(|item| self.is_current(&item.view, placed)) {
                Some(item) => Arc::clone(item),
                None => Arc::new(self.collect_one(placed, &holdings.steam_id)),
            }
        });
        items.collect()
    }

    /// Whether everything but the raw item is still as the view has it.
    fn is_current(&self, view: &ItemView, placed: Placed<'_>) -> bool {
        view.location_id == placed.location_id
            && view.location_name == placed.location_name
            && view.note.as_ref() == self.notes.get(&view.id)
            && view.tradable_after.is_none_or(|until| until > self.now_ms)
    }

    fn collect_one(&self, placed: Placed<'_>, account_id: &str) -> CollectedItem {
        let Placed {
            raw,
            location_id,
            location_name,
        } = placed;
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

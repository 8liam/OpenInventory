//! Remembers decoded, priced items per account so a request only decodes them again when
//! something they depend on has changed.

use std::collections::HashMap;
use std::iter;
use std::sync::{Arc, Mutex};

use bytes::Bytes;
use indexmap::IndexMap;
use oi_core::items::types::ItemView;
use oi_steam::GcItem;
use serde::{Serialize, Serializer};

use super::catalog::Catalog;
use super::collect::{CollectedItem, Collector, Holdings};
use crate::clock::Clock;
use crate::db::{Database, DbError};
use crate::prices::PriceBook;
use crate::sync::lock;

/// One entry per account and price scope; the least recently used goes first.
const MAX_ENTRIES: usize = 16;
/// Serialised item lists are several MB each at 11k items, so only a few are kept.
const MAX_BODIES: usize = 2;

/// One account's items, shared between requests.
pub type SharedItems = Arc<Vec<CollectedItem>>;

/// What one request wants items for.
#[derive(Clone)]
pub struct CollectRequest {
    pub catalog: Arc<Catalog>,
    pub book: Arc<PriceBook>,
    /// Currency and marketplace, so each price scope keeps its own entry.
    pub scope: String,
}

#[derive(Debug, thiserror::Error)]
pub enum CollectError {
    #[error(transparent)]
    Db(#[from] DbError),
    #[error("the items could not be written as JSON: {0}")]
    Json(#[from] serde_json::Error),
}

struct Entry {
    /// What the items were made from.
    request: CollectRequest,
    holdings: Holdings,
    notes: HashMap<String, String>,
    items: SharedItems,
    built_at: i64,
    /// When the first trade hold ends and `tradable_after` has to become `None`.
    expires_at: Option<i64>,
}

struct Body {
    parts: Vec<SharedItems>,
    currency: String,
    price_updated_at: i64,
    json: Bytes,
}

#[derive(Default)]
struct Entries {
    items: IndexMap<String, Entry>,
    bodies: IndexMap<String, Body>,
}

/// Every call blocks; see [`crate::blocking`]. Items are decoded under a lock, so requests that
/// arrive together wait for one another instead of doing the same work.
pub struct CollectCache {
    db: Arc<Database>,
    clock: Arc<dyn Clock>,
    entries: Mutex<Entries>,
}

fn raw_items(holdings: &Holdings) -> impl Iterator<Item = &Arc<GcItem>> {
    let stored = holdings.units.iter().flat_map(|unit| &unit.items);
    holdings.inventory.iter().chain(stored)
}

/// The revision alone is not enough: a new Game Coordinator session replaces the inventory
/// without any item event, so the items themselves are compared too. The entry keeps its items
/// alive, so an address can't have been reused.
fn same_holdings(then: &Holdings, now: &Holdings) -> bool {
    then.revision == now.revision
        && then.inventory.len() == now.inventory.len()
        && then.units.len() == now.units.len()
        && iter::zip(&then.units, &now.units).all(|(then, now)| {
            then.id == now.id && then.name == now.name && then.items.len() == now.items.len()
        })
        && iter::zip(raw_items(then), raw_items(now)).all(|(then, now)| Arc::ptr_eq(then, now))
}

impl Entry {
    fn is_current(
        &self,
        request: &CollectRequest,
        holdings: &Holdings,
        notes: &HashMap<String, String>,
        now_ms: i64,
    ) -> bool {
        now_ms >= self.built_at
            && self.expires_at.is_none_or(|expiry| now_ms < expiry)
            && Arc::ptr_eq(&self.request.catalog, &request.catalog)
            && Arc::ptr_eq(&self.request.book, &request.book)
            && same_holdings(&self.holdings, holdings)
            && self.notes == *notes
    }
}

/// Stores `value` as the most recently used and drops the oldest beyond `max`.
fn remember<V>(map: &mut IndexMap<String, V>, key: String, value: V, max: usize) {
    map.shift_remove(&key);
    map.insert(key, value);
    while map.len() > max {
        map.shift_remove_index(0);
    }
}

struct Views<'a>(&'a [SharedItems]);

impl Serialize for Views<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let views = self.0.iter().flat_map(|part| part.iter());
        serializer.collect_seq(views.map(|item| &item.view))
    }
}

/// `InventoryResponse`, written from items that are shared.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ItemsWire<'a> {
    items: Views<'a>,
    currency: &'a str,
    price_updated_at: i64,
}

impl CollectCache {
    pub fn new(db: Arc<Database>, clock: Arc<dyn Clock>) -> Self {
        Self {
            db,
            clock,
            entries: Mutex::default(),
        }
    }

    pub fn collect(
        &self,
        holdings: Holdings,
        request: &CollectRequest,
    ) -> Result<SharedItems, DbError> {
        let notes = self.db.load_item_notes(&holdings.steam_id)?;
        let now_ms = self.clock.now_ms();
        let key = format!("{} {}", holdings.steam_id, request.scope);
        let mut entries = lock(&self.entries);
        let known = entries.items.shift_remove(&key);
        let entry = known
            .filter(|entry| entry.is_current(request, &holdings, &notes, now_ms))
            .unwrap_or_else(|| build_entry(request.clone(), holdings, notes, now_ms));
        let items = Arc::clone(&entry.items);
        remember(&mut entries.items, key, entry, MAX_ENTRIES);
        Ok(items)
    }

    /// Items of several accounts, one list each, in account order.
    pub fn collect_all(
        &self,
        accounts: Vec<Holdings>,
        request: &CollectRequest,
    ) -> Result<Vec<SharedItems>, DbError> {
        accounts
            .into_iter()
            .map(|holdings| self.collect(holdings, request))
            .collect()
    }

    /// The `/api/items` response body, serialised once for as long as the items stay the same.
    pub fn items_body(
        &self,
        accounts: Vec<Holdings>,
        request: &CollectRequest,
        currency: &str,
    ) -> Result<Bytes, CollectError> {
        let ids = accounts.iter().map(|account| account.steam_id.as_str());
        let key = iter::once(request.scope.as_str())
            .chain(ids)
            .collect::<Vec<_>>()
            .join(" ");
        let parts = self.collect_all(accounts, request)?;
        let price_updated_at = request.book.fetched_at;
        let mut entries = lock(&self.entries);
        let known = entries.bodies.shift_remove(&key).filter(|body| {
            body.currency == currency
                && body.price_updated_at == price_updated_at
                && iter::zip(&body.parts, &parts).all(|(then, now)| Arc::ptr_eq(then, now))
        });
        let body = match known {
            Some(body) => body,
            None => Body {
                json: serde_json::to_vec(&ItemsWire {
                    items: Views(&parts),
                    currency,
                    price_updated_at,
                })?
                .into(),
                parts,
                currency: currency.to_owned(),
                price_updated_at,
            },
        };
        let json = body.json.clone();
        remember(&mut entries.bodies, key, body, MAX_BODIES);
        Ok(json)
    }
}

fn build_entry(
    request: CollectRequest,
    holdings: Holdings,
    notes: HashMap<String, String>,
    now_ms: i64,
) -> Entry {
    let collector = Collector {
        catalog: &request.catalog,
        book: &request.book,
        notes: &notes,
        now_ms,
    };
    let items = collector.collect(&holdings);
    let expires_at = items
        .iter()
        .filter_map(|item| item.view.tradable_after)
        .min();
    Entry {
        items: Arc::new(items),
        request,
        holdings,
        notes,
        built_at: now_ms,
        expires_at,
    }
}

/// The views of several accounts' items, in order.
pub fn views(parts: &[SharedItems]) -> impl Iterator<Item = &ItemView> {
    parts
        .iter()
        .flat_map(|part| part.iter())
        .map(|item| &item.view)
}

//! Stand-ins for the clock, the network and the data folder.

use std::path::Path;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use jiff::tz::{Offset, TimeZone};
use oi_core::items::types::{INVENTORY_LOCATION_ID, ItemView};
use oi_steam::GcItem;
use serde_json::{Value, json};
use tempfile::TempDir;

use crate::clock::{Clock, millis};
use crate::db::Database;
use crate::http::{Fetch, FetchError, FetchRequest, FetchResponse};
use crate::prices::PriceBook;

pub(crate) const STEAM_ID: &str = "76561190000000001";
pub(crate) const OTHER_STEAM_ID: &str = "76561190000000002";
/// 2027-01-15T08:00:00Z
pub(crate) const NOW: i64 = 1_800_000_000_000;

pub(crate) fn utc_plus_ten() -> TimeZone {
    TimeZone::fixed(Offset::constant(10))
}

/// Stands still until told otherwise.
pub(crate) struct TestClock(AtomicI64);

impl TestClock {
    pub(crate) fn new() -> Arc<Self> {
        Arc::new(Self(AtomicI64::new(NOW)))
    }

    pub(crate) fn set(&self, now_ms: i64) {
        self.0.store(now_ms, Ordering::Relaxed);
    }

    pub(crate) fn advance(&self, by: Duration) {
        self.0.fetch_add(millis(by), Ordering::Relaxed);
    }
}

impl Clock for TestClock {
    fn now_ms(&self) -> i64 {
        self.0.load(Ordering::Relaxed)
    }
}

/// A body with status 200 is enough for most tests.
impl From<&str> for FetchResponse {
    fn from(body: &str) -> Self {
        Self {
            status: 200,
            url: String::new(),
            body: body.to_owned().into(),
        }
    }
}

type Answer = dyn Fn(&FetchRequest) -> Result<FetchResponse, FetchError> + Send + Sync;

/// Answers every request from a function and remembers what was asked.
pub(crate) struct TestFetch {
    answer: Box<Answer>,
    requests: Mutex<Vec<FetchRequest>>,
}

impl TestFetch {
    pub(crate) fn new(
        answer: impl Fn(&FetchRequest) -> Result<FetchResponse, FetchError> + Send + Sync + 'static,
    ) -> Arc<Self> {
        Arc::new(Self {
            answer: Box::new(answer),
            requests: Mutex::default(),
        })
    }

    pub(crate) fn requests(&self) -> Vec<FetchRequest> {
        self.requests.lock().unwrap().clone()
    }
}

impl Fetch for TestFetch {
    fn fetch(&self, request: FetchRequest) -> BoxFuture<'_, Result<FetchResponse, FetchError>> {
        async move {
            // Let other callers in first, as a real request does.
            tokio::task::yield_now().await;
            self.requests.lock().unwrap().push(request.clone());
            let mut response = (self.answer)(&request)?;
            if response.url.is_empty() {
                response.url = request.url;
            }
            Ok(response)
        }
        .boxed()
    }
}

/// A database in a folder of its own, which goes with it.
pub(crate) struct TestDb {
    pub(crate) db: Arc<Database>,
    pub(crate) clock: Arc<TestClock>,
    dir: TempDir,
}

impl TestDb {
    pub(crate) fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let clock = TestClock::new();
        let db = Arc::new(Database::open(dir.path(), clock.clone()).unwrap());
        Self { db, clock, dir }
    }

    pub(crate) fn path(&self) -> &Path {
        self.dir.path()
    }

    /// Another connection to the same files.
    pub(crate) fn reopen(&self) -> Database {
        Database::open(self.path(), self.clock.clone()).unwrap()
    }
}

/// An item with only the fields a test cares about, in the stored JSON form.
pub(crate) fn gc_item(fields: Value) -> GcItem {
    serde_json::from_value(fields).unwrap()
}

/// A price book of `[name, price]` pairs.
pub(crate) fn book_of(prices: &[(&str, f64)], fetched_at: i64) -> PriceBook {
    let entries: Vec<_> = prices
        .iter()
        .map(|(name, price)| json!([name, { "price": price }]))
        .collect();
    serde_json::from_value(json!({"fetchedAt": fetched_at, "entries": entries})).unwrap()
}

/// A nameless item in the inventory, for tests to fill in.
pub(crate) fn item_view(id: &str) -> ItemView {
    ItemView {
        id: id.to_owned(),
        name: String::new(),
        market_hash_name: None,
        image_url: None,
        rarity_color: None,
        rarity_name: None,
        category: String::new(),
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
        location_id: INVENTORY_LOCATION_ID.to_owned(),
        location_name: "Inventory".to_owned(),
        collections: Vec::new(),
        account_id: STEAM_ID.to_owned(),
        note: None,
        inspect_link: None,
    }
}

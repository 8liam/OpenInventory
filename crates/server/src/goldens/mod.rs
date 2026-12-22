//! What the TypeScript server returned for the fixture in `fixtures/parity`, recorded by
//! `scripts/goldens/record-server.ts`. Text is compared as text, so a number written another way
//! or a field out of place fails too.

mod calculations;
mod database;
mod items;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use jiff::tz::TimeZone;
use oi_core::settings::config::Marketplace;
use oi_steam::GcItem;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::http::Fetch;
use crate::items::catalog::Catalog;
use crate::items::{CollectCache, CollectRequest, Holdings, SharedItems, UnitContents};
use crate::prices::{PriceBook, PriceBooks};
use crate::test_support::{TestClock, TestDb, TestFetch};

/// `NOW` and the other constants of `scripts/goldens/server-setup.ts` and `record-server.ts`.
const NOW: i64 = 1_794_994_200_000;
const PILE_ACCOUNT: &str = "76561198000000000";
const NOTED_ITEM: &str = "41000000119";
const NOTE: &str = "Blue gem";

fn fixture(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(path)
}

fn read(path: &str) -> String {
    fs::read_to_string(fixture(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The recorded lines of a golden.
fn lines(name: &str) -> Vec<String> {
    let text = read(&format!("golden/server/{name}.jsonl"));
    text.lines().map(str::to_owned).collect()
}

fn parsed<T: DeserializeOwned>(name: &str) -> Vec<T> {
    let lines = lines(name);
    lines
        .iter()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}

/// Compares text without printing two whole responses when they differ.
#[track_caller]
fn assert_written(actual: &impl Serialize, expected: &str, what: &str) {
    const CONTEXT: usize = 120;
    let actual = serde_json::to_string(actual).unwrap();
    if actual == expected {
        return;
    }
    let pairs = actual.bytes().zip(expected.bytes());
    let at = pairs.take_while(|(a, b)| a == b).count();
    let around = |text: &str| {
        let part = &text.as_bytes()[at.saturating_sub(CONTEXT)..text.len().min(at + CONTEXT)];
        String::from_utf8_lossy(part).into_owned()
    };
    panic!(
        "{what} differs at {at}\n  rust: {}\n  node: {}",
        around(&actual),
        around(expected)
    );
}

/// A part of a golden as JSON text.
fn text(value: &Value) -> String {
    serde_json::to_string(value).unwrap()
}

/// Serves the price feeds and the item data from `fixtures/parity`.
fn fixture_network() -> Arc<dyn Fetch> {
    TestFetch::new(|request| {
        let (_, file) = request.url.rsplit_once('/').unwrap();
        let folder = if request.url.contains("prices.csgotrader.app") {
            "feeds"
        } else {
            "catalog"
        };
        Ok(read(&format!("parity/{folder}/{file}")).as_str().into())
    })
}

fn clock() -> Arc<TestClock> {
    let clock = TestClock::new();
    clock.set(NOW);
    clock
}

fn unit(id: &str, name: &str, items: Vec<GcItem>) -> UnitContents {
    UnitContents {
        id: id.to_owned(),
        name: name.to_owned(),
        items: items.into_iter().map(Arc::new).collect(),
    }
}

fn items_of(value: &Value) -> Vec<GcItem> {
    serde_json::from_value(value.clone()).unwrap()
}

/// The fixture accounts, with everything in their loose inventories and units.
fn fixture_holdings() -> Vec<Holdings> {
    let accounts: Value = serde_json::from_str(&read("parity/gateway.json")).unwrap();
    let accounts = accounts.as_object().unwrap().iter();
    accounts
        .map(|(steam_id, account)| Holdings {
            steam_id: steam_id.clone(),
            revision: 1,
            inventory: items_of(&account["inventory"])
                .into_iter()
                .map(Arc::new)
                .collect(),
            units: account["units"]
                .as_array()
                .unwrap()
                .iter()
                .map(|raw| {
                    let name = |field: &str| raw[field].as_str().unwrap();
                    unit(name("id"), name("name"), items_of(&raw["items"]))
                })
                .collect(),
        })
        .collect()
}

fn pile_holdings() -> Holdings {
    let pile = &parsed::<Value>("skin-pile")[0];
    let loose = items_of(&pile["loose"]).into_iter().map(Arc::new);
    Holdings {
        steam_id: PILE_ACCOUNT.to_owned(),
        revision: 1,
        inventory: loose.collect(),
        units: vec![unit("unit", "Unit", items_of(&pile["stored"]))],
    }
}

/// The catalog, the prices and both sets of items, as the recorder had them.
struct Recorded {
    catalog: Arc<Catalog>,
    book: Arc<PriceBook>,
    /// One entry per fixture account.
    accounts: Vec<SharedItems>,
    pile: SharedItems,
}

impl Recorded {
    async fn load() -> Self {
        let test = TestDb::new();
        let clock = clock();
        let network = fixture_network();
        let catalog = Arc::new(Catalog::load(&test.db, &*network).await.unwrap());
        let books = PriceBooks::new(Arc::clone(&test.db), network, clock.clone());
        let book = books.get("USD", Marketplace::Buff163, false).await.unwrap();
        let holdings = fixture_holdings();
        for account in &holdings {
            test.db
                .set_item_note(&account.steam_id, NOTED_ITEM, Some(NOTE))
                .unwrap();
        }
        let cache = CollectCache::new(Arc::clone(&test.db), clock);
        let request = CollectRequest {
            catalog: Arc::clone(&catalog),
            book: Arc::clone(&book),
            scope: "USD:buff163".to_owned(),
        };
        let pile = cache.collect(pile_holdings(), &request).unwrap();
        let accounts = cache.collect_all(holdings, &request).unwrap();
        Self {
            catalog,
            book,
            accounts,
            pile,
        }
    }
}

/// The zone the recorder ran in.
fn zone(name: &str) -> TimeZone {
    TimeZone::get(name).unwrap()
}

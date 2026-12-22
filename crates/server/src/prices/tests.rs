use std::sync::Mutex;
use std::time::Duration;

use serde_json::{Value, json};

use super::*;
use crate::test_support::{NOW, TestDb, TestFetch};

const RATES: &str = "exchange_rates";

/// Serves these files, and 404 for any other, until they are replaced.
#[derive(Clone)]
struct Files(Arc<Mutex<Value>>);

struct Setup {
    test: TestDb,
    http: Arc<TestFetch>,
    files: Files,
    books: PriceBooks,
}

impl Setup {
    fn new(files: Value) -> Self {
        let test = TestDb::new();
        let files = Files(Arc::new(Mutex::new(files)));
        let served = files.clone();
        let http = TestFetch::new(move |request| {
            let files = served.0.lock().unwrap();
            let name = request
                .url
                .strip_prefix("https://prices.csgotrader.app/latest/");
            let file = name.and_then(|name| files.get(name.strip_suffix(".json")?));
            Ok(file.map_or_else(
                || FetchResponse {
                    status: 404,
                    ..FetchResponse::from("nope")
                },
                |file| file.to_string().as_str().into(),
            ))
        });
        let books = PriceBooks::new(test.db.clone(), http.clone(), test.clock.clone());
        Self {
            test,
            http,
            files,
            books,
        }
    }

    fn serve(&self, files: Value) {
        *self.files.0.lock().unwrap() = files;
    }

    /// Books as a new process would have them.
    fn restart(&self) -> PriceBooks {
        PriceBooks::new(
            self.test.db.clone(),
            self.http.clone(),
            self.test.clock.clone(),
        )
    }

    fn calls(&self) -> usize {
        self.http.requests().len()
    }
}

async fn usd_book(marketplace: Marketplace, feed: Value) -> Arc<PriceBook> {
    let setup = Setup::new(json!({RATES: {"USD": 1}, marketplace.as_str(): feed}));
    setup.books.get("USD", marketplace, false).await.unwrap()
}

#[tokio::test]
async fn a_feeds_prices_are_converted_and_unusable_ones_left_out() {
    let setup = Setup::new(json!({
        RATES: {"AAA": 2},
        "buff163": {
            "AK-47 | Redline (Field-Tested)": {"starting_at": {"price": 10}},
            "Unlisted": {"starting_at": null},
            "Zero": {"starting_at": {"price": 0}},
            "Negative": {"starting_at": {"price": -4}},
            "Text": {"starting_at": {"price": "12"}},
        },
    }));
    let book = setup.books.get("AAA", Marketplace::Buff163, false).await;
    let book = book.unwrap();
    assert_eq!(book.len(), 1);
    assert_eq!(book.price("AK-47 | Redline (Field-Tested)"), Some(20.0));
    assert_eq!(book.fetched_at, NOW);
}

#[tokio::test]
async fn steam_falls_back_from_24_hours_to_7_to_30_day_averages() {
    let book = usd_book(
        Marketplace::Steam,
        json!({
            "day": {"last_24h": 1, "last_7d": 2, "last_30d": 3},
            "week": {"last_24h": 0, "last_7d": 2, "last_30d": 3},
            "month": {"last_7d": null, "last_30d": 3},
        }),
    )
    .await;
    let prices = ["day", "week", "month"].map(|name| book.price(name));
    assert_eq!(prices, [Some(1.0), Some(2.0), Some(3.0)]);
}

#[tokio::test]
async fn doppler_phases_are_converted_and_junk_phases_dropped() {
    let setup = Setup::new(json!({
        RATES: {"CCC": 3},
        "buff163": {"Doppler Knife": {"starting_at": {
            "price": 100, "doppler": {"Phase 1": 100, "Ruby": 500, "Broken": null},
        }}},
    }));
    let book = setup.books.get("CCC", Marketplace::Buff163, false).await;
    let book = book.unwrap();
    let price = |phase| book.phase_price("Doppler Knife", phase);
    assert_eq!(price(None), Some(300.0));
    assert_eq!(price(Some("Phase 1")), Some(300.0));
    assert_eq!(price(Some("Ruby")), Some(1500.0));
    assert_eq!(price(Some("Broken")), Some(300.0));
}

#[tokio::test]
async fn an_unknown_currency_is_an_error_rather_than_free_items() {
    let setup = Setup::new(json!({RATES: {"USD": 1, "ZERO": 0, "TEXT": "1"}, "skinport": {}}));
    for currency in ["ZZZ", "ZERO", "TEXT"] {
        let error = setup
            .books
            .get(currency, Marketplace::Skinport, false)
            .await
            .unwrap_err();
        assert_eq!(
            error.to_string(),
            format!("No exchange rate for {currency}")
        );
    }
}

fn case_at(price: f64) -> Value {
    json!({RATES: {"USD": 1, "AAA": 1.5}, "skinport": {"Case": {"starting_at": price}}})
}

#[tokio::test]
async fn a_book_is_kept_in_memory_and_on_disk_for_ten_minutes() {
    let setup = Setup::new(case_at(1.0));
    let get = |books: PriceBooks| async move {
        books
            .get("USD", Marketplace::Skinport, false)
            .await
            .unwrap()
    };
    let first = get(setup.books.clone()).await;
    assert!(Arc::ptr_eq(&first, &get(setup.books.clone()).await));
    let restarted = setup.restart();
    let (a, b) = tokio::join!(get(restarted.clone()), get(restarted.clone()));
    assert_eq!(a, first);
    assert!(Arc::ptr_eq(&a, &b), "both readers of the row get one book");
    assert_eq!(setup.calls(), 2, "one feed and one rates file");

    setup
        .test
        .clock
        .advance(Duration::from_millis(10 * 60_000 - 1));
    get(setup.books.clone()).await;
    assert_eq!(setup.calls(), 2);
    setup.serve(case_at(3.0));
    setup.test.clock.advance(Duration::from_millis(2));
    assert_eq!(get(setup.books.clone()).await.price("Case"), Some(3.0));
    assert_eq!(setup.calls(), 4);
}

#[tokio::test]
async fn loads_that_overlap_share_their_downloads() {
    let setup = Setup::new(case_at(2.0));
    let get = |currency, force| setup.books.get(currency, Marketplace::Skinport, force);
    let (a, b, euro) = tokio::join!(get("USD", true), get("USD", true), get("AAA", true));
    let a = a.unwrap();
    assert!(Arc::ptr_eq(&a, &b.unwrap()));
    assert_eq!(a.price("Case"), Some(2.0));
    assert_eq!(euro.unwrap().price("Case"), Some(3.0));
    assert_eq!(
        setup.calls(),
        2,
        "one feed and one rates file for both currencies"
    );

    get("USD", true).await.unwrap();
    assert_eq!(setup.calls(), 4, "a later refresh fetches current data");
}

#[tokio::test]
async fn a_failed_refresh_falls_back_to_the_last_book() {
    let setup = Setup::new(case_at(4.0));
    let get = |books: PriceBooks, force| async move {
        books
            .get("USD", Marketplace::Skinport, force)
            .await
            .unwrap()
    };
    let first = get(setup.books.clone(), false).await;
    setup.serve(json!({}));
    assert!(Arc::ptr_eq(&first, &get(setup.books.clone(), true).await));
    // From the database, past its time, after a restart.
    setup.test.clock.advance(Duration::from_secs(3600));
    assert_eq!(get(setup.restart(), false).await.price("Case"), Some(4.0));
}

#[tokio::test]
async fn an_outage_with_nothing_stored_fails_every_waiter_and_is_not_reused() {
    let setup = Setup::new(json!({}));
    let get = |currency| setup.books.get(currency, Marketplace::Skinport, false);
    let (first, second) = tokio::join!(get("USD"), get("AAA"));
    for error in [first.unwrap_err(), second.unwrap_err()] {
        assert_eq!(error.to_string(), "Price source returned 404");
    }
    let before = setup.calls();
    setup.serve(case_at(5.0));
    assert_eq!(get("USD").await.unwrap().price("Case"), Some(5.0));
    assert_eq!(setup.calls(), before + 2);
}

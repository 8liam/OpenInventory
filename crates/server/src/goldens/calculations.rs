use oi_core::cases::types::OpeningKind;
use oi_core::items::tradeup_types::{Refusable, TradeUpFinderOptions};
use oi_core::items::types::ItemView;
use serde::Deserialize;
use serde_json::value::RawValue;

use super::*;
use crate::cases::parser::parse_history_page;
use crate::cases::stats::build_case_stats;
use crate::cases::types::{HistoryEvent, HistoryPage};
use crate::dashboard::{DashboardInput, build_dashboard, merge_histories};
use crate::db::ValueSnapshot;
use crate::items::views;
use crate::tradeup::{candidates, compute_trade_up, find_trade_ups, list_trade_up_candidates};

const CURRENCY: &str = "USD";

#[derive(Deserialize)]
struct RecordedBook<'a> {
    marketplace: String,
    /// The feed's text when it is not the fixture's.
    feed: Option<String>,
    #[serde(borrow)]
    stored: &'a RawValue,
}

#[tokio::test]
async fn price_books_are_stored_as_node_stored_them() {
    for line in lines("prices") {
        let RecordedBook {
            marketplace,
            feed,
            stored,
        } = serde_json::from_str(&line).unwrap();
        let market = Marketplace::parse(&marketplace).unwrap();
        let feed = feed.unwrap_or_else(|| read(&format!("parity/feeds/{marketplace}.json")));
        let network = TestFetch::new(move |request| {
            if request.url.ends_with("exchange_rates.json") {
                return Ok(read("parity/feeds/exchange_rates.json").as_str().into());
            }
            Ok(feed.as_str().into())
        });
        let test = TestDb::new();
        let books = PriceBooks::new(Arc::clone(&test.db), network, clock());
        books.get("EUR", market, true).await.unwrap();
        let key = format!("prices:v2:EUR:{marketplace}");
        let written = test.db.cached_stale(&key).unwrap().unwrap();
        let written: Box<RawValue> = serde_json::from_str(&written).unwrap();
        assert_written(&written, stored.get(), &marketplace);
    }
}

fn snapshots(value: &Value) -> Vec<ValueSnapshot> {
    let number = |entry: &Value, field: &str| entry[field].as_f64().unwrap();
    let entries = value.as_array().unwrap().iter();
    entries
        .map(|entry| ValueSnapshot {
            taken_at: entry["takenAt"].as_i64().unwrap(),
            total_value: number(entry, "totalValue"),
            inventory_value: number(entry, "inventoryValue"),
            storage_value: number(entry, "storageValue"),
            item_count: serde_json::from_value(entry["itemCount"].clone()).unwrap(),
        })
        .collect()
}

#[tokio::test]
async fn dashboards_come_out_as_in_node() {
    let recorded = Recorded::load().await;
    let goldens: Vec<Value> = parsed("dashboards");
    let (first, dashboards) = goldens.split_first().unwrap();
    let series: Vec<_> = first["series"]
        .as_array()
        .unwrap()
        .iter()
        .map(snapshots)
        .collect();
    let merged = merge_histories(&series, first["bucketMs"].as_i64().unwrap());
    assert!(merged.len() > series[0].len());
    assert_eq!(merged, snapshots(&first["merged"]));

    let pile = [Arc::clone(&recorded.pile)];
    let everything: Vec<&ItemView> = views(&recorded.accounts).chain(views(&pile)).collect();
    let groups = [
        everything,
        views(&pile).collect(),
        views(&recorded.accounts[..1]).collect(),
    ];
    assert_eq!(dashboards.len(), 4);
    for golden in dashboards {
        let group = usize::try_from(golden["group"].as_u64().unwrap()).unwrap();
        let built = build_dashboard(&DashboardInput {
            items: &groups[group],
            history: &snapshots(&golden["history"]),
            currency: CURRENCY,
            price_updated_at: Some(NOW),
            units_loaded: 1,
            units_total: 2,
            now_ms: NOW,
        });
        assert_written(&built, &text(&golden["dashboard"]), "dashboard");
    }
}

#[tokio::test]
async fn trade_ups_list_price_and_rank_as_in_node() {
    let recorded = Recorded::load().await;
    let pile = [Arc::clone(&recorded.pile)];
    let candidates = candidates(&pile);
    let (catalog, book) = (&recorded.catalog, &recorded.book);
    let mut found_any = 0;
    for golden in parsed::<Value>("trade-ups") {
        if let Some(options) = golden.get("options") {
            let options = TradeUpFinderOptions {
                rarity_id: options["rarityId"].as_str().unwrap().to_owned(),
                stat_trak: serde_json::from_value(options["statTrak"].clone()).unwrap(),
                include_storage: options["includeStorage"].as_bool().unwrap(),
            };
            let found = find_trade_ups(&candidates, &options, catalog, book, CURRENCY);
            for result in &found.results {
                let ids: Vec<&String> = result.inputs.iter().map(|input| &input.id).collect();
                assert_eq!(ids, result.input_ids.iter().collect::<Vec<_>>());
            }
            found_any += found.results.len();
            let mut found = serde_json::to_value(found).unwrap();
            for result in found["results"].as_array_mut().unwrap() {
                result.as_object_mut().unwrap().shift_remove("inputs");
            }
            assert_written(&found, &text(&golden["found"]), &format!("{options:?}"));
            continue;
        }
        let rarity = golden["rarityId"].as_str().unwrap();
        if let Some(listed) = golden.get("listed") {
            match list_trade_up_candidates(&candidates, rarity, catalog, CURRENCY) {
                Refusable::Ready(list) => {
                    let ids: Vec<&str> = list.candidates.iter().map(|view| &*view.id).collect();
                    assert_eq!(serde_json::to_value(ids).unwrap(), *listed, "{rarity}");
                }
                refused @ Refusable::Refused { .. } => {
                    assert_written(&refused, &text(listed), rarity);
                }
            }
            continue;
        }
        let selected: Vec<&str> = golden["selected"]
            .as_array()
            .unwrap()
            .iter()
            .map(|id| id.as_str().unwrap())
            .collect();
        let odds = compute_trade_up(&candidates, &selected, rarity, catalog, book, CURRENCY);
        assert_written(&odds, &text(&golden["odds"]), rarity);
    }
    assert!(found_any > 200);
}

#[test]
fn case_statistics_match_for_every_kind_of_opening() {
    let golden = &parsed::<Value>("case-stats")[0];
    let zone = zone(golden["timeZone"].as_str().unwrap());
    let events: Vec<HistoryEvent> = serde_json::from_value(golden["events"].clone()).unwrap();
    let kinds = golden["stats"].as_array().unwrap();
    assert_eq!(kinds.len(), 5);
    for entry in kinds {
        let kind: OpeningKind = serde_json::from_value(entry["kind"].clone()).unwrap();
        let stats = build_case_stats(&events, kind, &zone);
        assert_written(&stats, &text(&entry["stats"]), &format!("{kind:?}"));
    }
}

#[test]
fn a_real_history_page_reads_to_the_same_events() {
    let page = include_str!("../../../../fixtures/steam-community/history-page.json");
    let page: HistoryPage = serde_json::from_str(page).unwrap();
    for golden in parsed::<Value>("history-pages") {
        let zone = zone(golden["timeZone"].as_str().unwrap());
        let events = parse_history_page(&page, &zone);
        assert_written(&events, &text(&golden["events"]), "page");
    }
}

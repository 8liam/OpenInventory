//! JSON recorded from the TypeScript app (`fixtures/golden/core/record-wire.ts`) against the wire
//! types.
#![allow(
    clippy::unwrap_used,
    reason = "clippy exempts test functions but not the helpers they share"
)]

use oi_core::cases::types::{CaseStats, CasesResponse};
use oi_core::items::dashboard_types::Dashboard;
use oi_core::items::tradeup_types::{
    Refusable, TradeUpCandidatesResponse, TradeUpFinderResponse, TradeUpOddsResponse,
};
use oi_core::items::types::{InventoryResponse, ItemView, TerminalOfferResponse};
use oi_core::storage::types::{
    AppSnapshot, AuthState, AuthStatus, StorageSnapshot, StorageUnit, TransferState,
};
use oi_core::watchlist::types::{WatchlistResponse, WatchlistSearchResponse};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

const SERVER: &str = include_str!("../../../fixtures/golden/core/wire/server.json");
const FIXTURES: &str = include_str!("../../../fixtures/golden/core/wire/fixtures.json");

/// Fields TypeScript may leave out but Rust, like the server, always writes.
const NULLABLE_OPTIONAL: [&str; 4] = ["paintSeed", "paintIndex", "minWear", "maxWear"];

fn section(file: &str, name: &str) -> Value {
    serde_json::from_str::<Value>(file).unwrap()[name].take()
}

/// Reads a response the server sent and checks that writing it again gives the same bytes.
fn byte_exact<T: Serialize + DeserializeOwned>(name: &str) -> T {
    let recorded = section(SERVER, name);
    round_trip(recorded.as_str().unwrap())
}

fn round_trip<T: Serialize + DeserializeOwned>(recorded: &str) -> T {
    let value: T = serde_json::from_str(recorded).unwrap();
    assert_eq!(serde_json::to_string(&value).unwrap(), recorded);
    value
}

#[test]
fn inventory_is_byte_compatible() {
    let response: InventoryResponse = byte_exact("inventory");
    let first = &response.items[0];
    assert_eq!(first.wear, Some(0.00001234));
    assert_eq!(first.custom_name.as_deref(), Some("=SUM(\"a\")\n\u{1}"));
    assert_eq!(first.charms[0].pattern, Some(42));
    assert_eq!(first.min_wear, Some(0.0));
    assert_eq!(response.items[1].min_wear, None);
    assert!(response.items[5].terminal.unwrap().is_final_offer);
}

#[test]
fn terminal_offers_are_byte_compatible() {
    let response: TerminalOfferResponse = byte_exact("terminalOffers");
    assert_eq!(response.offers[0].price, Some(12.5));
}

#[test]
fn dashboard_is_byte_compatible() {
    let dashboard: Dashboard = byte_exact("dashboard");
    assert_eq!(dashboard.price_updated_at, None);
    assert!(dashboard.change.day.is_some() && dashboard.change.month.is_none());
    assert!(
        dashboard
            .by_rarity
            .iter()
            .any(|slice| slice.color.is_some())
    );
    assert!(dashboard.by_wear.iter().all(|slice| slice.color.is_none()));
}

#[test]
fn trade_up_answers_are_byte_compatible() {
    let candidates: TradeUpCandidatesResponse = byte_exact("candidates");
    assert!(matches!(candidates, Refusable::Ready(ready) if ready.candidates.len() == 11));
    let refused: TradeUpCandidatesResponse = byte_exact("candidatesRefused");
    assert_eq!(
        refused,
        Refusable::Refused {
            reason: "This rarity cannot be traded up.".to_owned()
        }
    );
    let odds: TradeUpOddsResponse = byte_exact("odds");
    assert!(matches!(odds, Refusable::Ready(ready) if ready.average_float == 0.03571428571428571));
    let refused: TradeUpOddsResponse = byte_exact("oddsRefused");
    assert!(matches!(refused, Refusable::Refused { .. }));
    let finder: TradeUpFinderResponse = byte_exact("finder");
    assert!(!finder.results.is_empty());
}

#[test]
fn an_answer_without_a_boolean_ok_is_an_error() {
    for bad in [
        r#"{"reason":"x"}"#,
        r#"{"ok":"false","reason":"x"}"#,
        r#"{"ok":false}"#,
    ] {
        assert!(
            serde_json::from_str::<TradeUpOddsResponse>(bad).is_err(),
            "{bad}"
        );
    }
}

#[test]
fn case_stats_are_byte_compatible() {
    let stats: CaseStats = byte_exact("caseStats");
    assert_eq!(stats.cases_to_first_gold, Some(2));
    assert_eq!(stats.case_rarities.len(), 5);
    let drops: CaseStats = byte_exact("dropStats");
    assert_eq!(
        (drops.first_opened_at, drops.cases_since_gold),
        (None, None)
    );
}

#[test]
fn snapshots_are_byte_compatible() {
    let app: AppSnapshot = byte_exact("appSnapshot");
    assert_eq!(app.accounts[0].display_name.as_deref(), Some("saved name"));
    assert_eq!(app.accounts[1].account.label, None);
    let empty: AppSnapshot = byte_exact("emptyAppSnapshot");
    assert_eq!(empty.login, AuthState::SignedOut);

    let snapshots: Vec<StorageSnapshot> = section(SERVER, "snapshots")
        .as_array()
        .unwrap()
        .iter()
        .map(|recorded| round_trip(recorded.as_str().unwrap()))
        .collect();
    let mut statuses: Vec<AuthStatus> = snapshots.iter().map(|s| s.auth.status()).collect();
    statuses.dedup();
    assert_eq!(
        statuses,
        [
            AuthStatus::SignedOut,
            AuthStatus::Idle,
            AuthStatus::QrPending,
            AuthStatus::Connecting,
            AuthStatus::Ready,
            AuthStatus::Error,
            AuthStatus::Idle,
        ]
    );
    let last = snapshots.last().map(|snapshot| &snapshot.transfer);
    assert!(
        matches!(last, Some(TransferState::Finished { cancelled: true, failures, .. }) if failures.len() == 1)
    );
}

#[test]
fn watchlist_is_byte_compatible() {
    let list: WatchlistResponse = byte_exact("watchlist");
    assert_eq!(list.entries[0].item.price, Some(0.0000015));
    assert_eq!(list.entries[0].owned_count, 1);
    assert_eq!(list.entries[1].added_price, None);
    let search: WatchlistSearchResponse = byte_exact("watchlistSearch");
    assert_eq!(search.results.len(), 3);
}

/// Adds the fields an author may have left out, as `null`.
fn with_nullable_fields(value: &mut Value) {
    match value {
        Value::Array(entries) => entries.iter_mut().for_each(with_nullable_fields),
        Value::Object(fields) => {
            if fields.contains_key("isSouvenir") {
                for name in NULLABLE_OPTIONAL {
                    fields.entry(name).or_insert(Value::Null);
                }
            }
            fields.values_mut().for_each(with_nullable_fields);
        }
        _ => {}
    }
}

fn same_json<T: Serialize + DeserializeOwned>(name: &str) -> Vec<T> {
    let mut recorded = section(FIXTURES, name);
    let values: Vec<T> = serde_json::from_value(recorded.clone()).unwrap();
    with_nullable_fields(&mut recorded);
    let written: Value = serde_json::from_str(&serde_json::to_string(&values).unwrap()).unwrap();
    assert_eq!(written, recorded, "{name}");
    values
}

#[test]
fn test_fixtures_and_site_mocks_keep_every_field() {
    let items = same_json::<ItemView>("items");
    assert_eq!(items[0].paint_seed, None);
    assert_eq!(same_json::<StorageUnit>("units").len(), 4);
    assert_eq!(same_json::<Dashboard>("dashboards").len(), 2);
    assert_eq!(same_json::<CaseStats>("caseStats").len(), 1);
    assert_eq!(same_json::<CasesResponse>("cases").len(), 2);
    assert_eq!(same_json::<TradeUpOddsResponse>("odds").len(), 2);
}

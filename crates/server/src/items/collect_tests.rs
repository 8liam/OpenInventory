use std::sync::Arc;
use std::time::Duration;

use serde_json::{Value, json};

use super::catalog::Catalog;
use super::{CollectCache, CollectRequest, Holdings, SharedItems, UnitContents};
use crate::prices::PriceBook;
use crate::test_support::{NOW, OTHER_STEAM_ID, STEAM_ID, TestDb, book_of, gc_item};

const UNIT: &str = "900";

fn item(id: &str) -> Arc<oi_steam::GcItem> {
    Arc::new(gc_item(json!({"id": id, "def_index": 1})))
}

fn book_at(price: f64, fetched_at: i64) -> Arc<PriceBook> {
    Arc::new(book_of(&[("Fixture", price)], fetched_at))
}

struct Setup {
    test: TestDb,
    account: Holdings,
    cache: CollectCache,
    request: CollectRequest,
}

impl Setup {
    /// Items 1 and 2 loose, item 3 in a unit.
    fn new() -> Self {
        let test = TestDb::new();
        let catalog = Catalog::from_json(json!({
            "base_weapons": [{"name": "Fixture", "def_index": 1}],
        }));
        Self {
            account: Holdings {
                steam_id: STEAM_ID.to_owned(),
                revision: 1,
                inventory: vec![item("1"), item("2")],
                units: vec![UnitContents {
                    id: UNIT.to_owned(),
                    name: "Unit".to_owned(),
                    items: vec![item("3")],
                }],
            },
            cache: CollectCache::new(test.db.clone(), test.clock.clone()),
            request: CollectRequest {
                catalog: Arc::new(catalog),
                book: book_at(10.0, NOW),
                scope: "USD:skinport".to_owned(),
            },
            test,
        }
    }

    fn collect(&self, request: &CollectRequest) -> SharedItems {
        self.cache.collect(self.account.clone(), request).unwrap()
    }

    fn body_of(&self, accounts: &[Holdings], request: &CollectRequest) -> Value {
        let body = self.cache.items_body(accounts.to_vec(), request, "USD");
        serde_json::from_slice(&body.unwrap()).unwrap()
    }

    /// The items the API answers with now.
    fn items(&self) -> Value {
        self.body_of(std::slice::from_ref(&self.account), &self.request)["items"].take()
    }

    fn note(&self, note: Option<&str>) {
        self.test.db.set_item_note(STEAM_ID, "1", note).unwrap();
    }
}

fn ids(items: &Value) -> Vec<&str> {
    let items = items.as_array().unwrap().iter();
    items.map(|item| item["id"].as_str().unwrap()).collect()
}

#[test]
fn items_and_body_are_reused_while_nothing_changes() {
    let setup = Setup::new();
    let request = &setup.request;
    assert!(Arc::ptr_eq(
        &setup.collect(request),
        &setup.collect(request)
    ));
    let body = || {
        let accounts = vec![setup.account.clone()];
        setup.cache.items_body(accounts, request, "USD").unwrap()
    };
    assert_eq!(body().as_ptr(), body().as_ptr());
}

#[test]
fn a_note_shows_when_added_edited_and_removed() {
    let setup = Setup::new();
    for note in [None, Some("keep"), Some("sell"), None] {
        setup.note(note);
        assert_eq!(setup.items()[0]["note"], json!(note));
    }
}

#[test]
fn a_move_into_a_unit_and_its_new_name_show() {
    let mut setup = Setup::new();
    assert_eq!(ids(&setup.items()), ["1", "2", "3"]);
    let moved = setup.account.inventory.remove(0);
    setup.account.units[0].items.push(moved);
    let items = setup.items();
    assert_eq!(ids(&items), ["2", "3", "1"]);
    assert_eq!(items[2]["locationId"], UNIT);
    assert_eq!(items[0]["locationId"], "inventory");
    setup.account.units[0].name = "Knives".to_owned();
    assert_eq!(setup.items()[2]["locationName"], "Knives");
}

#[test]
fn items_replaced_without_a_revision_change_show() {
    let mut setup = Setup::new();
    setup.items();
    let renamed = gc_item(json!({"id": "1", "def_index": 1, "custom_name": "Renamed"}));
    setup.account.inventory[0] = Arc::new(renamed);
    assert_eq!(setup.items()[0]["customName"], "Renamed");
    setup.account.inventory = vec![item("1"), item("4")];
    assert_eq!(ids(&setup.items()), ["1", "4", "3"]);
}

#[test]
fn a_new_revision_decodes_again() {
    let mut setup = Setup::new();
    let before = setup.collect(&setup.request);
    setup.account.revision += 1;
    assert!(!Arc::ptr_eq(&before, &setup.collect(&setup.request)));
}

#[test]
fn a_change_decodes_only_the_items_it_touches() {
    let mut setup = Setup::new();
    let before = setup.collect(&setup.request);
    let reused = |now: &SharedItems| {
        let is_known = |item: &_| before.iter().any(|known| Arc::ptr_eq(known, item));
        now.iter().map(is_known).collect::<Vec<_>>()
    };
    // Items 1 and 2 are loose, item 3 is in a unit.
    setup.account.revision += 1;
    assert_eq!(reused(&setup.collect(&setup.request)), [true, true, true]);
    setup.note(Some("keep"));
    assert_eq!(reused(&setup.collect(&setup.request)), [false, true, true]);
    setup.note(None);
    let moved = setup.account.inventory.remove(0);
    setup.account.units[0].items.push(moved);
    assert_eq!(reused(&setup.collect(&setup.request)), [true, true, false]);
    setup.request.book = book_at(12.0, NOW + 1);
    let repriced = setup.collect(&setup.request);
    assert_eq!(reused(&repriced), [false, false, false]);
}

#[test]
fn the_body_is_written_once_for_a_revision_that_changes_no_item() {
    let mut setup = Setup::new();
    let body = |setup: &Setup| {
        let accounts = vec![setup.account.clone()];
        let body = setup.cache.items_body(accounts, &setup.request, "USD");
        body.unwrap()
    };
    let before = body(&setup);
    setup.account.revision += 1;
    assert_eq!(before.as_ptr(), body(&setup).as_ptr());
    setup.account.inventory.swap(0, 1);
    assert_ne!(before, body(&setup));
}

#[test]
fn a_price_refresh_shows_in_the_same_scope() {
    let mut setup = Setup::new();
    assert_eq!(setup.items()[0]["price"], 10);
    setup.request.book = book_at(12.0, NOW + 1);
    let body = setup.body_of(std::slice::from_ref(&setup.account), &setup.request);
    assert_eq!(body["items"][0]["price"], 12);
    assert_eq!(body["priceUpdatedAt"], NOW + 1);
}

#[test]
fn currencies_and_marketplaces_are_kept_apart() {
    let mut setup = Setup::new();
    // All fetched at once, so only the scope tells them apart.
    for (scope, price) in [
        ("USD:skinport", 10),
        ("EUR:skinport", 9),
        ("USD:buff163", 7),
        ("USD:skinport", 10),
    ] {
        setup.request.scope = scope.to_owned();
        setup.request.book = book_at(f64::from(price), NOW);
        assert_eq!(setup.items()[0]["price"], price, "{scope}");
    }
}

#[test]
fn accounts_can_be_added_removed_and_signed_in_again() {
    let setup = Setup::new();
    let holding = |steam_id: &str, id| Holdings {
        steam_id: steam_id.to_owned(),
        revision: 1,
        inventory: vec![item(id)],
        units: Vec::new(),
    };
    let other = holding(OTHER_STEAM_ID, "8");
    let items = |accounts: &[Holdings]| setup.body_of(accounts, &setup.request)["items"].take();
    assert_eq!(
        ids(&items(&[setup.account.clone(), other.clone()])),
        ["1", "2", "3", "8"]
    );
    assert_eq!(items(&[other])[0]["accountId"], OTHER_STEAM_ID);
    assert_eq!(items(&[]), json!([]));
    // A new login starts over with a revision that can match the old one.
    assert_eq!(ids(&items(&[holding(STEAM_ID, "9")])), ["9"]);
}

#[test]
fn a_trade_hold_clears_the_moment_it_ends() {
    let mut setup = Setup::new();
    // NOW and a minute.
    let held = json!({"id": "1", "def_index": 1, "tradable_after": "2027-01-15T08:01:00.000Z"});
    setup.account.inventory = vec![Arc::new(gc_item(held))];
    let until = || setup.items()[0]["tradableAfter"].take();
    assert_eq!(until(), NOW + 60_000);
    setup.test.clock.advance(Duration::from_millis(59_999));
    assert_eq!(until(), NOW + 60_000);
    setup.test.clock.advance(Duration::from_millis(1));
    assert_eq!(until(), Value::Null);
}

#[test]
fn the_least_recently_used_entry_goes_first_beyond_sixteen() {
    let setup = Setup::new();
    let in_scope = |scope: String| {
        let request = CollectRequest {
            scope,
            ..setup.request.clone()
        };
        setup.collect(&request)
    };
    let first = in_scope("first".to_owned());
    let second = in_scope("second".to_owned());
    for scope in 0..14 {
        in_scope(scope.to_string());
    }
    assert!(Arc::ptr_eq(&first, &in_scope("first".to_owned())));
    in_scope("one more".to_owned());
    assert!(Arc::ptr_eq(&first, &in_scope("first".to_owned())));
    assert!(!Arc::ptr_eq(&second, &in_scope("second".to_owned())));
}

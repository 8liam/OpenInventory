use std::sync::Arc;
use std::time::Duration;

use oi_core::storage::config::item_data;
use serde_json::{Value, json};

use super::config::{FIELDS, FIELDS_KEY_PREFIX, REWRITE_DELAY};
use super::project::signature;
use super::{Catalog, MarketItemLook};
use crate::http::{FetchError, FetchResponse};
use crate::test_support::{NOW, TestDb, TestFetch, gc_item};

const CORRUPT_ROW: &str = "{not json";
const STICKER_HASH: &str = "Sticker | Fixture";
const STICKER_IMAGE: &str = "https://cdn.example.test/fixture.png";
const OLD_IMAGE: &str = "https://cdn.example.test/old.png";
const STICKERS: &str = "items:stickers";
const SKINS: &str = "items:skins_not_grouped";
const PAST_TTL: Duration = item_data::CACHE_TTL.saturating_add(Duration::from_millis(1));

fn sticker() -> Value {
    json!({"name": STICKER_HASH, "market_hash_name": STICKER_HASH, "image": STICKER_IMAGE})
}

fn offline() -> Arc<TestFetch> {
    TestFetch::new(|_| Err(FetchError::Failed("offline".to_owned())))
}

/// Serves `rows` as the named file and an empty list for every other one.
fn serving(file: &'static str, rows: &Value) -> Arc<TestFetch> {
    let body = rows.to_string();
    TestFetch::new(move |request| {
        let wanted = request.url.ends_with(&format!("/{file}.json"));
        Ok(if wanted { body.as_str() } else { "[]" }.into())
    })
}

async fn load(test: &TestDb, http: &TestFetch) -> Catalog {
    Catalog::load(&test.db, http).await.unwrap()
}

fn stored(test: &TestDb, key: &str) -> Option<String> {
    test.db.cached_stale(key).unwrap()
}

fn stored_json(test: &TestDb, key: &str) -> Value {
    serde_json::from_str(&stored(test, key).unwrap()).unwrap()
}

fn image(catalog: &Catalog) -> Option<String> {
    catalog.skin_image(STICKER_HASH)
}

/// The stored sticker rows once a deferred rewrite has had time to run.
async fn after_startup(test: &TestDb) -> String {
    tokio::time::sleep(REWRITE_DELAY + Duration::from_secs(1)).await;
    stored(test, STICKERS).unwrap()
}

#[tokio::test]
async fn corrupt_rows_with_no_network_give_an_empty_catalog() {
    for row in [CORRUPT_ROW, "{}", ""] {
        let test = TestDb::new();
        test.db.set_cached(STICKERS, row).unwrap();
        let catalog = load(&test, &offline()).await;
        assert_eq!(catalog.market_hash_names().len(), 0);
        test.clock.advance(PAST_TTL);
        let catalog = load(&test, &offline()).await;
        assert_eq!(catalog.market_hash_names().len(), 0);
    }
}

#[tokio::test]
async fn a_corrupt_fresh_row_is_refetched_and_replaced() {
    let test = TestDb::new();
    test.db.set_cached(STICKERS, CORRUPT_ROW).unwrap();
    let catalog = load(&test, &serving("stickers", &json!([sticker()]))).await;
    assert_eq!(image(&catalog).as_deref(), Some(STICKER_IMAGE));
    assert_eq!(stored_json(&test, STICKERS), json!([sticker()]));
}

#[tokio::test(start_paused = true)]
async fn a_full_cached_row_is_rewritten_slim_but_only_after_start_up() {
    let test = TestDb::new();
    let mut full = sticker();
    full["description"] = json!("long");
    let raw = json!([full]).to_string();
    test.db.set_cached(STICKERS, &raw).unwrap();
    let catalog = load(&test, &offline()).await;
    assert_eq!(image(&catalog).as_deref(), Some(STICKER_IMAGE));
    assert_eq!(stored(&test, STICKERS).as_deref(), Some(raw.as_str()));
    assert_eq!(after_startup(&test).await, json!([sticker()]).to_string());
    let fields = format!("{FIELDS_KEY_PREFIX}stickers");
    assert_eq!(stored(&test, &fields), Some(signature(FIELDS)));
}

#[tokio::test(start_paused = true)]
async fn a_slim_row_is_left_alone() {
    let test = TestDb::new();
    // The spaces would not survive a rewrite.
    let raw = format!("[ {} ]", sticker());
    test.db.set_cached(STICKERS, &raw).unwrap();
    load(&test, &offline()).await;
    assert_eq!(after_startup(&test).await, raw);
}

#[tokio::test]
async fn fetched_rows_are_cached_escaped_to_ascii_with_the_same_values() {
    let test = TestDb::new();
    let mut starred = sticker();
    starred["name"] = json!("★ Karambit 😀");
    let rows = json!([starred]);
    load(&test, &serving("stickers", &rows)).await;
    assert!(stored(&test, STICKERS).unwrap().is_ascii());
    assert_eq!(stored_json(&test, STICKERS), rows);
}

/// A sticker row cut with another version's field list, still within its TTL.
fn cut_by_another_version() -> TestDb {
    let test = TestDb::new();
    let mut older = sticker();
    older["image"] = json!(OLD_IMAGE);
    let db = &test.db;
    db.set_cached(STICKERS, &json!([older]).to_string())
        .unwrap();
    let fields = format!("{FIELDS_KEY_PREFIX}stickers");
    db.set_cached(&fields, r#"["name"]"#).unwrap();
    test
}

#[tokio::test]
async fn rows_cut_with_another_field_list_are_refetched_and_marked_current() {
    let test = cut_by_another_version();
    let catalog = load(&test, &serving("stickers", &json!([sticker()]))).await;
    assert_eq!(image(&catalog).as_deref(), Some(STICKER_IMAGE));
    let fields = stored(&test, &format!("{FIELDS_KEY_PREFIX}stickers"));
    // Recorded from `CATALOG_FIELDS_SIGNATURE` in Node.
    assert_eq!(
        fields.as_deref(),
        Some(
            r#"{"id":true,"name":true,"def_index":true,"image":true,"video":true,"market_hash_name":true,"paint_index":true,"phase":true,"stattrak":true,"souvenir":true,"skin_id":true,"min_float":true,"max_float":true,"category":{"name":true},"rarity":{"id":true,"name":true,"color":true},"weapon":{"weapon_id":true},"wear":{"name":true},"tint":{"id":true},"contains":{"id":true},"contains_rare":{"id":true,"name":true,"image":true,"paint_index":true,"phase":true}}"#
        )
    );
}

#[tokio::test]
async fn rows_cut_with_another_field_list_are_still_used_offline() {
    let test = cut_by_another_version();
    let catalog = load(&test, &offline()).await;
    assert_eq!(image(&catalog).as_deref(), Some(OLD_IMAGE));
}

#[tokio::test]
async fn a_second_load_reads_the_cache_until_it_is_a_day_old() {
    let test = TestDb::new();
    let http = serving("stickers", &json!([sticker()]));
    load(&test, &http).await;
    assert_eq!(http.requests().len(), 14);
    let catalog = load(&test, &http).await;
    assert_eq!(image(&catalog).as_deref(), Some(STICKER_IMAGE));
    assert_eq!(http.requests().len(), 14);
    test.clock.advance(PAST_TTL);
    load(&test, &http).await;
    assert_eq!(http.requests().len(), 28);
}

#[tokio::test]
async fn an_answer_that_is_not_a_list_is_not_cached_and_stale_data_is_kept() {
    for (status, body) in [
        (200, "<!doctype html><title>Maintenance</title>"),
        (200, r#"{"message":"moved"}"#),
        (503, "[]"),
    ] {
        let test = TestDb::new();
        let raw = json!([sticker()]).to_string();
        test.db.set_cached(STICKERS, &raw).unwrap();
        test.clock.advance(PAST_TTL);
        let http = TestFetch::new(move |_| {
            Ok(FetchResponse {
                status,
                ..body.into()
            })
        });
        let catalog = load(&test, &http).await;
        assert_eq!(image(&catalog).as_deref(), Some(STICKER_IMAGE));
        assert_eq!(stored(&test, STICKERS), Some(raw));
        assert_eq!(stored(&test, "items:crates"), None);
    }
}

#[tokio::test]
async fn one_bad_record_does_not_take_its_file_with_it() {
    let test = TestDb::new();
    let rows = json!([{"name": null}, sticker()]);
    let catalog = load(&test, &serving("stickers", &rows)).await;
    assert_eq!(image(&catalog).as_deref(), Some(STICKER_IMAGE));
}

#[tokio::test]
async fn market_items_have_an_image_and_a_rarity_colour() {
    let mut rare = sticker();
    rare["rarity"] = json!({"id": "rarity_rare", "name": "High Grade", "color": "#4b69ff"});
    let catalog = load(&TestDb::new(), &serving("stickers", &json!([rare]))).await;
    assert_eq!(
        catalog.market_item(STICKER_HASH),
        Some(MarketItemLook {
            image_url: Some(STICKER_IMAGE.to_owned()),
            rarity_color: Some("#4b69ff".to_owned()),
        })
    );
    assert_eq!(catalog.market_item("Sticker | Unknown"), None);
    let names: Vec<_> = catalog.market_hash_names().map(|name| &**name).collect();
    assert_eq!(names, [STICKER_HASH]);
}

#[tokio::test]
async fn a_vanilla_knife_has_its_categorys_rarity_colour() {
    let test = TestDb::new();
    let painted = json!([{
        "name": "★ Karambit | Fade (Factory New)",
        "market_hash_name": "★ Karambit | Fade (Factory New)",
        "category": {"name": "Knives"},
        "rarity": {"id": "rarity_ancient_weapon", "name": "Covert", "color": "#eb4b4b"},
        "weapon": {"weapon_id": 507, "name": "Karambit"},
        "paint_index": "38",
    }]);
    let vanilla = json!([{
        "name": "★ Karambit", "market_hash_name": "★ Karambit", "category": {"name": "Knives"},
    }]);
    test.db.set_cached(SKINS, &painted.to_string()).unwrap();
    test.db
        .set_cached("items:base_weapons", &vanilla.to_string())
        .unwrap();
    let catalog = load(&test, &offline()).await;
    let look = catalog.market_item("★ Karambit").unwrap();
    assert_eq!(look.rarity_color.as_deref(), Some("#eb4b4b"));
}

const REDLINE: &str = "AK-47 | Redline (Field-Tested)";

fn full_skin() -> Value {
    json!([{
        "id": "skin-1",
        "skin_id": "skin-1",
        "name": REDLINE,
        "description": "long text nobody reads",
        "market_hash_name": REDLINE,
        "image": "https://cdn.example.test/redline.png",
        "weapon": {"weapon_id": 7, "name": "AK-47"},
        "paint_index": "282",
        "wear": {"id": "wear_2", "name": "Field-Tested"},
        "rarity": null,
        "crates": [{"id": "crate-1", "name": "Crate"}],
    }])
}

#[tokio::test]
async fn fetched_rows_are_cached_with_only_the_fields_the_server_reads() {
    let test = TestDb::new();
    load(&test, &serving("skins_not_grouped", &full_skin())).await;
    assert_eq!(
        stored(&test, SKINS).as_deref(),
        Some(
            r#"[{"id":"skin-1","skin_id":"skin-1","name":"AK-47 | Redline (Field-Tested)","market_hash_name":"AK-47 | Redline (Field-Tested)","image":"https://cdn.example.test/redline.png","weapon":{"weapon_id":7},"paint_index":"282","wear":{"name":"Field-Tested"},"rarity":null}]"#
        )
    );
}

#[tokio::test]
async fn a_full_row_cached_by_an_older_version_still_loads() {
    let test = TestDb::new();
    test.db.set_cached(SKINS, &full_skin().to_string()).unwrap();
    test.clock.advance(PAST_TTL);
    let catalog = load(&test, &offline()).await;
    let item = gc_item(json!({"id": "1", "def_index": 7, "paint_index": 282, "paint_wear": 0.2}));
    let view = catalog.describe(&item, NOW).view;
    assert_eq!(view.name, REDLINE);
    assert_eq!(
        view.image_url.as_deref(),
        Some("https://cdn.example.test/redline.png")
    );
}

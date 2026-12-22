//! A database the Node store wrote must open as it is, and read the same.

use rusqlite::Connection;
use serde_json::json;
use tempfile::TempDir;

use super::*;
use crate::db::{Database, DbError, SnapshotKey};

const DB_FILE: &str = "openinventory.db";

fn node_database() -> TempDir {
    let dir = tempfile::tempdir().unwrap();
    let db = Connection::open(dir.path().join(DB_FILE)).unwrap();
    db.execute_batch(&read("golden/server/database.sql"))
        .unwrap();
    dir
}

fn schema(path: &Path) -> Vec<(String, Option<String>)> {
    let db = Connection::open(path.join(DB_FILE)).unwrap();
    let mut found = db
        .prepare("SELECT name, sql FROM sqlite_master ORDER BY name")
        .unwrap();
    let rows = found.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
    rows.unwrap().map(Result::unwrap).collect()
}

/// The same shape as `readBack` in `scripts/goldens/server-database.ts`.
fn read_back(db: &Database) -> Result<Value, DbError> {
    let mut accounts = Vec::new();
    for account in db.list_accounts()? {
        let id = account.steam_id.as_str();
        let units = db.load_units(id)?;
        let key = SnapshotKey {
            steam_id: id,
            currency: "USD:buff163",
        };
        let snapshots = db.list_snapshots(key)?;
        accounts.push(json!({
            "account": account,
            "units": units.iter().map(|unit| json!({
                "id": unit.unit_id, "itemCount": unit.item_count, "items": unit.items,
            })).collect::<Vec<_>>(),
            "notes": db.load_item_notes(id)?,
            "snapshots": snapshots.iter().map(|snapshot| json!({
                "takenAt": snapshot.taken_at,
                "totalValue": snapshot.total_value,
                "inventoryValue": snapshot.inventory_value,
                "storageValue": snapshot.storage_value,
                "itemCount": snapshot.item_count,
            })).collect::<Vec<_>>(),
            "events": db.load_history_events(id)?,
            "sync": db.load_history_progress(id)?,
        }));
    }
    let watchlist = db.list_watchlist()?;
    Ok(json!({
        "accounts": accounts,
        "prices": db.cached_stale("prices:v2:USD:steam")?,
        "watchlist": watchlist.iter().map(|row| json!({
            "marketHashName": row.market_hash_name,
            "addedAt": row.added_at,
            "addedPrice": row.added_price,
        })).collect::<Vec<_>>(),
    }))
}

/// Whole floats and integers are one kind of number in JavaScript.
fn as_js(value: Value) -> Value {
    match value {
        Value::Number(number) => json!(number.as_f64()),
        Value::Array(list) => list.into_iter().map(as_js).collect(),
        Value::Object(fields) => {
            let fields = fields.into_iter();
            fields.map(|(name, value)| (name, as_js(value))).collect()
        }
        other => other,
    }
}

#[test]
fn a_database_written_by_node_opens_unchanged_and_reads_the_same() {
    let dir = node_database();
    let before = schema(dir.path());
    let db = Database::open(dir.path(), clock()).unwrap();
    let expected = parsed::<Value>("database").remove(0);
    assert_eq!(as_js(read_back(&db).unwrap()), as_js(expected));
    drop(db);
    assert_eq!(schema(dir.path()), before);
}

#[test]
fn a_new_database_has_the_schema_node_makes() {
    let dir = tempfile::tempdir().unwrap();
    drop(Database::open(dir.path(), clock()).unwrap());
    assert_eq!(schema(dir.path()), schema(node_database().path()));
}

/// Everything read from Node's file and stored again is the text Node had stored.
#[test]
fn units_and_events_are_stored_as_node_stored_them() {
    let dir = node_database();
    let stored = |db: &Connection| -> Vec<(String, String)> {
        let sql = "SELECT unit_id, items_json FROM unit_contents UNION ALL
            SELECT event_id, event_json FROM history_events UNION ALL
            SELECT 'sync ' || steam_id, state_json FROM history_sync ORDER BY 1";
        let mut rows = db.prepare(sql).unwrap();
        let rows = rows.query_map([], |row| Ok((row.get(0)?, row.get(1)?)));
        rows.unwrap().map(Result::unwrap).collect()
    };
    let raw = Connection::open(dir.path().join(DB_FILE)).unwrap();
    let before = stored(&raw);
    assert!(before.len() >= 7);

    let db = Database::open(dir.path(), clock()).unwrap();
    for account in db.list_accounts().unwrap() {
        let id = account.steam_id.as_str();
        for unit in db.load_units(id).unwrap() {
            db.save_unit(id, &unit.unit_id, unit.item_count, &unit.items)
                .unwrap();
        }
        let events = db.load_history_events(id).unwrap();
        raw.execute("DELETE FROM history_events WHERE steam_id = ?", [id])
            .unwrap();
        db.save_history_events(id, &events).unwrap();
        let progress = db.load_history_progress(id).unwrap().unwrap();
        db.save_history_progress(id, &progress).unwrap();
    }
    assert_eq!(stored(&raw), before);
}

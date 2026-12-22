use std::fs::{self, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::Path;

use oi_core::accounts::types::AccountLabel;
use oi_core::watchlist::types::WatchlistAddedPrice;

use super::*;
use crate::cases::types::{HistoryCursor, HistoryEvent, HistoryProgress};
use crate::test_support::{NOW, OTHER_STEAM_ID, STEAM_ID, TestClock, TestDb};

const KEY: SnapshotKey<'_> = SnapshotKey {
    steam_id: STEAM_ID,
    currency: "USD",
};
const MINUTE: Duration = Duration::from_secs(60);

fn quarantined(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.contains(".corrupt-"))
        .collect()
}

fn snapshot(taken_at: i64, total_value: f64) -> ValueSnapshot {
    ValueSnapshot {
        taken_at,
        total_value,
        inventory_value: total_value,
        storage_value: 0.0,
        item_count: 3,
    }
}

fn totals(db: &Database) -> Vec<f64> {
    let series = db.list_snapshots(KEY).unwrap();
    series.iter().map(|snapshot| snapshot.total_value).collect()
}

fn event(id: &str, occurred_at: i64) -> HistoryEvent {
    HistoryEvent {
        id: id.to_owned(),
        occurred_at,
        description: format!("event {id}"),
        lost: Vec::new(),
        gained: Vec::new(),
    }
}

fn unit_ids(db: &Database, steam_id: &str) -> Vec<String> {
    let units = db.load_units(steam_id).unwrap();
    units.into_iter().map(|unit| unit.unit_id).collect()
}

#[test]
fn the_cache_honours_max_age_but_stale_reads_ignore_it() {
    let TestDb { db, clock, .. } = &TestDb::new();
    let cached = || db.cached("k", MINUTE).unwrap();
    assert_eq!(cached(), None);
    db.set_cached("k", "v1").unwrap();
    clock.advance(MINUTE);
    assert_eq!(cached().as_deref(), Some("v1"));
    clock.advance(Duration::from_millis(1));
    assert_eq!(cached(), None);
    assert_eq!(db.cached_stale("k").unwrap().as_deref(), Some("v1"));
    // A smaller form of the same value is as old as the value was.
    db.replace_cached("k", "v").unwrap();
    assert_eq!(cached(), None);
    assert_eq!(db.cached_stale("k").unwrap().as_deref(), Some("v"));
    db.set_cached("k", "v2").unwrap();
    assert_eq!(cached().as_deref(), Some("v2"));
}

#[test]
fn data_persists_across_reopening_the_same_directory() {
    let test = TestDb::new();
    test.db.set_cached("persist", "yes").unwrap();
    test.db.add_snapshot(KEY, &snapshot(NOW, 12.5)).unwrap();
    test.db
        .set_item_note(STEAM_ID, "7", Some("keep me"))
        .unwrap();
    let reopened = test.reopen();
    assert_eq!(
        reopened.cached_stale("persist").unwrap().as_deref(),
        Some("yes")
    );
    assert_eq!(totals(&reopened), [12.5]);
    assert_eq!(reopened.load_item_notes(STEAM_ID).unwrap()["7"], "keep me");
    assert!(quarantined(test.path()).is_empty());
}

#[test]
fn units_are_scoped_per_account_and_can_be_pruned_or_cleared() {
    let TestDb { db, .. } = &TestDb::new();
    db.save_unit(STEAM_ID, "a", 0, &[]).unwrap();
    db.save_unit(STEAM_ID, "b", 0, &[]).unwrap();
    db.save_unit(OTHER_STEAM_ID, "z", 0, &[]).unwrap();
    db.prune_units(STEAM_ID, &["a"]).unwrap();
    assert_eq!(unit_ids(db, STEAM_ID), ["a"]);
    assert_eq!(unit_ids(db, OTHER_STEAM_ID), ["z"]);
    db.clear_units(STEAM_ID).unwrap();
    assert!(unit_ids(db, STEAM_ID).is_empty());
    assert_eq!(unit_ids(db, OTHER_STEAM_ID), ["z"]);
}

#[test]
fn an_unreadable_unit_does_not_hide_the_others() {
    let TestDb { db, .. } = &TestDb::new();
    db.save_unit(STEAM_ID, "good", 0, &[]).unwrap();
    db.execute(
        "INSERT INTO unit_contents VALUES (?, 'bad', 1, '[{', 0)",
        [STEAM_ID],
    )
    .unwrap();
    assert_eq!(unit_ids(db, STEAM_ID), ["good"]);
}

#[test]
fn snapshots_list_in_time_order_per_currency_and_report_the_latest() {
    let TestDb { db, .. } = &TestDb::new();
    assert_eq!(db.last_snapshot_at(KEY).unwrap(), None);
    db.add_snapshot(KEY, &snapshot(NOW - 2000, 20.0)).unwrap();
    db.add_snapshot(KEY, &snapshot(NOW - 5000, 5.0)).unwrap();
    let euros = SnapshotKey {
        currency: "EUR",
        ..KEY
    };
    db.add_snapshot(euros, &snapshot(NOW, 99.0)).unwrap();
    assert_eq!(totals(db), [5.0, 20.0]);
    assert_eq!(db.last_snapshot_at(KEY).unwrap(), Some(NOW - 2000));
    // Same timestamp replaces rather than duplicating.
    db.add_snapshot(KEY, &snapshot(NOW - 2000, 21.0)).unwrap();
    assert_eq!(totals(db), [5.0, 21.0]);
}

#[test]
fn snapshots_past_the_retention_window_are_pruned_on_write() {
    let TestDb { db, .. } = &TestDb::new();
    let three_years = 3 * 365 * 86_400_000;
    db.add_snapshot(KEY, &snapshot(NOW - three_years, 1.0))
        .unwrap();
    db.add_snapshot(KEY, &snapshot(NOW, 2.0)).unwrap();
    assert_eq!(totals(db), [2.0]);
}

#[test]
fn history_events_dedupe_by_id_count_only_new_rows_and_bump_the_version() {
    let TestDb { db, .. } = &TestDb::new();
    let save = |events: &[HistoryEvent]| {
        let added = db.save_history_events(STEAM_ID, events).unwrap();
        (added, db.history_version())
    };
    assert_eq!(db.history_version(), 0);
    assert_eq!(save(&[event("a", 100), event("b", 200)]), (2, 1));
    assert_eq!(save(&[event("a", 100), event("c", 150)]), (1, 2));
    assert_eq!(save(&[event("a", 100)]), (0, 2));
    assert!(db.has_history_event(STEAM_ID, "c").unwrap());
    assert!(!db.has_history_event(OTHER_STEAM_ID, "c").unwrap());
    let stored = db.load_history_events(STEAM_ID).unwrap();
    let ids: Vec<&str> = stored.iter().map(|event| event.id.as_str()).collect();
    assert_eq!(ids, ["b", "c", "a"], "newest first");
}

#[test]
fn a_batch_of_history_events_is_stored_whole_or_not_at_all() {
    let TestDb { db, .. } = &TestDb::new();
    db.connection()
        .execute_batch(
            "CREATE TRIGGER refuse BEFORE INSERT ON history_events WHEN NEW.event_id = 'bad' BEGIN SELECT RAISE(ABORT, 'no'); END",
        )
        .unwrap();
    let batch = [event("good", 1), event("bad", 2)];
    assert!(db.save_history_events(STEAM_ID, &batch).is_err());
    assert!(!db.has_history_event(STEAM_ID, "good").unwrap());
    assert_eq!(db.history_version(), 0);
}

#[test]
fn history_progress_is_stored_as_node_wrote_it() {
    let TestDb { db, .. } = &TestDb::new();
    let stored = || -> String {
        db.first("SELECT state_json FROM history_sync", [], |row| row.get(0))
            .unwrap()
            .unwrap()
    };
    assert_eq!(db.load_history_progress(STEAM_ID).unwrap(), None);
    let mut progress = HistoryProgress {
        complete: true,
        resume_from: None,
        updated_at: 42,
    };
    db.save_history_progress(STEAM_ID, &progress).unwrap();
    assert_eq!(stored(), r#"{"complete":true,"updatedAt":42}"#);
    progress.resume_from = Some(HistoryCursor {
        time: 1,
        time_frac: 0,
        s: "x".to_owned(),
    });
    db.save_history_progress(STEAM_ID, &progress).unwrap();
    assert_eq!(
        stored(),
        r#"{"complete":true,"resumeFrom":{"time":1,"timeFrac":0,"s":"x"},"updatedAt":42}"#
    );
    assert_eq!(db.load_history_progress(STEAM_ID).unwrap(), Some(progress));
}

#[test]
fn history_reads_and_snapshot_retention_use_timestamp_indexes() {
    let TestDb { db, .. } = &TestDb::new();
    let plan = |sql: &str| -> String {
        let steps: Vec<String> = db
            .list(&format!("EXPLAIN QUERY PLAN {sql}"), ["1"], |row| {
                row.get("detail")
            })
            .unwrap();
        steps.join("\n")
    };
    let history = plan(
        "SELECT event_json FROM history_events WHERE steam_id = ? ORDER BY occurred_at DESC, event_id DESC",
    );
    assert!(history.contains("history_events_by_time"));
    assert!(!history.contains("TEMP B-TREE"));
    assert!(
        plan("DELETE FROM value_snapshots WHERE taken_at < ?").contains("value_snapshots_by_time")
    );
}

#[test]
fn a_file_that_is_not_a_database_is_quarantined_and_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join(DB_FILE);
    fs::write(&file, "this is not a sqlite database".repeat(100)).unwrap();
    let db = Database::open(dir.path(), TestClock::new()).unwrap();
    db.set_cached("k", "v").unwrap();
    assert_eq!(db.cached_stale("k").unwrap().as_deref(), Some("v"));
    assert_eq!(
        quarantined(dir.path()),
        ["openinventory.db.corrupt-2027-01-15T08-00-00-000Z"]
    );
}

#[test]
fn a_database_with_damaged_pages_is_set_aside_intact_never_deleted() {
    const DAMAGE: [u8; 4096] = [0xff; 4096];
    let dir = tempfile::tempdir().unwrap();
    let original = Database::open(dir.path(), TestClock::new()).unwrap();
    for i in 0..200 {
        original
            .set_cached(&format!("k{i}"), &"x".repeat(1024))
            .unwrap();
    }
    drop(original);
    let path = dir.path().join(DB_FILE);
    let size = fs::metadata(&path).unwrap().len();
    let mut file = OpenOptions::new().write(true).open(&path).unwrap();
    file.seek(SeekFrom::Start(size / 2)).unwrap();
    file.write_all(&DAMAGE).unwrap();
    drop(file);

    let db = Database::open(dir.path(), TestClock::new()).unwrap();
    assert_eq!(db.cached_stale("k0").unwrap(), None, "starts fresh");
    let moved = quarantined(dir.path());
    let kept = fs::metadata(dir.path().join(&moved[0])).unwrap().len();
    assert_eq!(kept, size, "the damaged copy is kept as it was");
}

#[test]
fn a_database_that_cannot_open_for_other_reasons_is_an_error_not_a_quarantine() {
    let dir = tempfile::tempdir().unwrap();
    fs::create_dir(dir.path().join(DB_FILE)).unwrap();
    assert!(Database::open(dir.path(), TestClock::new()).is_err());
    assert!(quarantined(dir.path()).is_empty());
}

#[test]
fn adding_an_account_twice_keeps_its_label_and_removing_it_keeps_its_history() {
    let TestDb { db, .. } = &TestDb::new();
    let labelled = |steam_id| {
        db.set_account_label(steam_id, Some(AccountLabel::Trade))
            .unwrap()
    };
    db.add_account(STEAM_ID).unwrap();
    db.add_account(OTHER_STEAM_ID).unwrap();
    assert!(labelled(STEAM_ID));
    db.add_account(STEAM_ID).unwrap();
    assert!(!labelled("76561190000000099"));
    let accounts = db.list_accounts().unwrap();
    let listed: Vec<_> = accounts
        .iter()
        .map(|account| (account.steam_id.as_str(), account.label))
        .collect();
    assert_eq!(
        listed,
        [
            (STEAM_ID, Some(AccountLabel::Trade)),
            (OTHER_STEAM_ID, None)
        ]
    );
    db.add_snapshot(KEY, &snapshot(NOW, 5.0)).unwrap();
    db.remove_account(STEAM_ID).unwrap();
    assert_eq!(db.list_accounts().unwrap().len(), 1);
    assert_eq!(totals(db), [5.0]);
}

#[test]
fn item_notes_belong_to_an_account_and_an_item() {
    let TestDb { db, .. } = &TestDb::new();
    let note = |steam_id| db.load_item_notes(steam_id).unwrap().get("100").cloned();
    assert_eq!(note(STEAM_ID), None);
    db.set_item_note(STEAM_ID, "100", Some("first")).unwrap();
    db.set_item_note(STEAM_ID, "100", Some("second")).unwrap();
    db.set_item_note(OTHER_STEAM_ID, "100", Some("other account"))
        .unwrap();
    assert_eq!(note(STEAM_ID).as_deref(), Some("second"));
    db.set_item_note(STEAM_ID, "100", None).unwrap();
    assert_eq!(note(STEAM_ID), None);
    assert_eq!(note(OTHER_STEAM_ID).as_deref(), Some("other account"));
}

const WATCHED: &str = "AK-47 | Redline (Field-Tested)";
const OTHER_WATCHED: &str = "AWP | Asiimov (Field-Tested)";

#[test]
fn the_watchlist_migration_upgrades_a_database_from_before_it_shipped() {
    let test = TestDb::new();
    test.db
        .connection()
        .execute_batch("DROP TABLE watchlist; PRAGMA user_version = 2")
        .unwrap();
    let db = test.reopen();
    assert_eq!(db.count_watchlist().unwrap(), 0);
    assert!(db.add_watchlist_entry(WATCHED, None).unwrap());
    assert_eq!(db.count_watchlist().unwrap(), 1);
}

#[test]
fn the_watchlist_is_oldest_first_and_adding_again_keeps_the_original_row() {
    let TestDb { db, .. } = &TestDb::new();
    let price = |price| WatchlistAddedPrice {
        price,
        currency: "USD".to_owned(),
        marketplace: "steam".to_owned(),
    };
    assert!(db.add_watchlist_entry(WATCHED, Some(&price(12.5))).unwrap());
    assert!(db.add_watchlist_entry(OTHER_WATCHED, None).unwrap());
    assert!(!db.add_watchlist_entry(WATCHED, Some(&price(99.0))).unwrap());
    let row = |name: &str, added_price| WatchlistRow {
        market_hash_name: name.to_owned(),
        added_at: NOW,
        added_price,
    };
    assert_eq!(
        db.list_watchlist().unwrap(),
        [row(WATCHED, Some(price(12.5))), row(OTHER_WATCHED, None)]
    );
    assert!(db.has_watchlist_entry(WATCHED).unwrap());

    db.remove_watchlist_entry(WATCHED).unwrap();
    db.remove_watchlist_entry("not listed").unwrap();
    assert_eq!(db.list_watchlist().unwrap(), [row(OTHER_WATCHED, None)]);
    assert!(!db.has_watchlist_entry(WATCHED).unwrap());
}

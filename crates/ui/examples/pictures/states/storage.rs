//! The Storage page and its organiser.

use super::{ADDED, BASE, ENDS, State, scroll_to_end, tick_rows};
use crate::harness::{Answers, MAIN, Screen};
use oi_core::accounts::config::ALL_ACCOUNTS;
use oi_core::items::view_mode::ItemViewMode;
use oi_core::organiser::rules::rules_storage_key;
use oi_ui::platform::Host;
use oi_ui::state::Route;
use serde_json::json;

const STORAGE: State = State {
    route: Route::Storage,
    ..BASE
};
/// After something was done to the page.
const CHANGED: State = State {
    widths: ENDS,
    ..STORAGE
};

/// Opens the unit after the first `before`. In a narrow window they have to go out of the way.
fn open_unit(screen: &mut Screen, count: &str, before: usize) {
    for hidden in (4 - before..4).rev() {
        let more = format!("+{hidden} more");
        if screen.find(&more).is_some() {
            screen.click(&more);
        }
    }
    screen.click(count);
}

/// Opens the organiser with the first `count` rules of the reference.
fn organise(screen: &mut Screen, count: usize) {
    let mut rules = vec![
        json!({
            "id": "rule-1",
            "targetUnitId": "40000000002",
            "conditions": [{ "kind": "category", "value": "Container" }],
        }),
        json!({
            "id": "rule-2",
            "targetUnitId": "40000000001",
            "conditions": [
                { "kind": "rarity", "value": "Mil-Spec Grade" },
                { "kind": "name", "value": "Elite" },
            ],
        }),
        json!({
            "id": "rule-3",
            "targetUnitId": "40000000003",
            "conditions": [{ "kind": "category", "value": "Charm" }],
        }),
        json!({
            "id": "rule-4",
            "targetUnitId": "49999999999",
            "conditions": [{ "kind": "name", "value": "Agent" }],
        }),
    ];
    rules.truncate(count);
    let rules = serde_json::Value::from(rules).to_string();
    screen.host.write_stored(&rules_storage_key(MAIN), &rules);
    screen.click("Organise…");
}

pub const STATES: [State; 16] = [
    State {
        name: "storage-list",
        ..STORAGE
    },
    State {
        name: "storage-grid",
        prepare: |screen| {
            screen.app(|app, cx| app.set_item_view(ItemViewMode::Grid, cx));
        },
        ..STORAGE
    },
    State {
        name: "storage-all",
        account: ALL_ACCOUNTS,
        ..STORAGE
    },
    State {
        name: "storage-full-unit",
        prepare: |screen| open_unit(screen, "999 items", 2),
        ..CHANGED
    },
    State {
        name: "storage-empty-unit",
        prepare: |screen| open_unit(screen, "0 items", 3),
        ..CHANGED
    },
    State {
        name: "storage-rename",
        prepare: |screen| screen.click("Rename storage unit: Play skins"),
        ..CHANGED
    },
    State {
        name: "storage-selection",
        prepare: |screen| {
            tick_rows(screen, "Redline (Minimal Wear)", 2);
            screen.click("Choose destination");
            screen.click("Cases & capsules (9/1000)");
            scroll_to_end(screen, "Storage units");
        },
        ..CHANGED
    },
    State {
        name: "organiser-no-rules",
        prepare: |screen| organise(screen, 0),
        ..CHANGED
    },
    State {
        name: "organiser-plan",
        full: true,
        prepare: |screen| organise(screen, 2),
        ..CHANGED
    },
    State {
        name: "organiser-problems",
        full: true,
        prepare: |screen| organise(screen, 4),
        ..CHANGED
    },
    State {
        name: "organiser-confirm",
        prepare: |screen| {
            organise(screen, 2);
            scroll_to_end(screen, "New rule");
            screen.click("Run plan…");
        },
        ..CHANGED
    },
    State {
        name: "organiser-form-invalid",
        prepare: |screen| {
            organise(screen, 0);
            screen.click("Add condition");
            screen.click("Add rule");
        },
        ..CHANGED
    },
    State {
        name: "loading-units",
        scenario: "loading-units",
        ..CHANGED
    },
    State {
        name: "transfer-plan-running",
        scenario: "plan-running",
        ..CHANGED
    },
    State {
        name: "empty-storage",
        scenario: "empty",
        account: ADDED,
        ..CHANGED
    },
    State {
        name: "loading-storage",
        answers: Answers::Never,
        ..CHANGED
    },
];

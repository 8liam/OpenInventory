//! The pages as a whole, with the server faked.

mod cases;
mod dashboard;
mod dom;
mod items;
mod items_filters;
mod samples;
mod storage;
mod storage_actions;

use crate::support::fixtures::{STEAM_ID_A, account_state, app_snapshot, storage_snapshot};
use crate::support::{FakeApi, Reply};
use oi_core::storage::types::{AccountState, AppSnapshot, StorageSnapshot};
use serde_json::json;

const DASHBOARD_API: &str = "/api/dashboard";
const CASES_API: &str = "/api/cases?";
const REGION: &str = "[role=region]";
const LOADING: &str = "[aria-busy=true]";
const ALERT: &str = "[role=alert]";

/// One signed-in account, whose storage is at `revision`.
fn signed_in(revision: u64, loading_units: bool) -> AppSnapshot {
    app_snapshot([AccountState {
        snapshot: StorageSnapshot {
            revision,
            loading_units,
            ..storage_snapshot()
        },
        ..account_state(STEAM_ID_A)
    }])
}

/// Answers every request under `path` with `body`.
fn serve(api: &FakeApi, path: &str, body: impl serde::Serialize) {
    let body = json!(body);
    api.respond(path, move |_| Reply::json(body.clone()));
}

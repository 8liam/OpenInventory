//! The whole app, drawn by GPUI without a screen, on the data the real server makes of the
//! fixture. Text is found by what it says and by where it was drawn.

#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a helper that fails should fail its test"
)]

// The fake Steam and Game Coordinator of the gateway's own tests, for the end-to-end tests that
// run the real gateway. They name each other from the root, so they sit here.
#[allow(
    dead_code,
    clippy::expect_used,
    reason = "the gateway's tests use the rest"
)]
#[path = "../../../steam/tests/gateway/coordinator.rs"]
mod coordinator;
#[allow(clippy::expect_used, reason = "it fails the test that uses it")]
#[path = "../../../steam/tests/protocol/fake_steam.rs"]
mod fake_steam;
#[path = "../../../steam/tests/protocol/goldens.rs"]
mod goldens;
#[allow(dead_code, reason = "the gateway's tests use the rest")]
#[path = "../../../steam/tests/gateway/items.rs"]
mod items;

mod accounts;
mod accounts_panel;
mod cases;
mod choices;
mod controls;
mod dashboard;
mod desktop;
mod dialogs;
#[path = "../e2e/mod.rs"]
mod e2e;
mod fields;
#[allow(dead_code, reason = "the pictures tool uses the rest")]
#[path = "../support/mod.rs"]
mod harness;
mod item_grid;
mod item_list;
mod item_transfer;
mod items_page;
mod layout;
mod live_host;
mod moves;
mod organiser;
mod own_server;
mod page_scroll;
mod pictures;
mod reconnecting;
mod settings;
mod sign_in;
mod states;
mod storage_page;
mod table;
mod terminal_offers;
mod terminals;
mod trade_up;
mod updates;
mod watchlist;
mod watchlist_search;

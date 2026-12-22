//! The whole app, drawn by GPUI without a screen, on the data the real server makes of the
//! fixture. Text is found by what it says and by where it was drawn.

#![expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a helper that fails should fail its test"
)]

mod accounts;
mod accounts_panel;
mod cases;
mod choices;
mod controls;
mod dashboard;
mod dialogs;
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
mod page_scroll;
mod reconnecting;
mod settings;
mod sign_in;
mod states;
mod storage_page;
mod table;
mod terminal_offers;
mod terminals;
mod watchlist;
mod watchlist_search;

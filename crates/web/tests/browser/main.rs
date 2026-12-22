//! Component tests, run in a headless browser. One binary, so they link once:
//! `cargo test -p oi-web --target wasm32-unknown-unknown --test browser`.
#![cfg(target_arch = "wasm32")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod client;
mod dashboard;
mod data_table;
mod figures;
mod interactive;
mod item_lists;
mod items;
mod opening_stats;
mod pages;
mod primitives;
mod router;
mod sample_pages;
mod settings;
mod shell;
mod storage;
mod stores;
mod support;
mod sync_banner;
mod terminals;
mod tradeup;
mod virtual_list;
mod watchlist;

wasm_bindgen_test::wasm_bindgen_test_configure!(run_in_browser);

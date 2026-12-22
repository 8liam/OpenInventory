use crate::support::{Golden, button, click, exists, find, mount, shows_text, text_of};
use leptos::prelude::*;
use oi_core::cases::types::{HistorySyncState, HistorySyncStatus};
use oi_web::components::sync_banner::SyncBanner;
use wasm_bindgen_test::wasm_bindgen_test;

const GOLDEN: &str = include_str!("../../../../fixtures/golden/dom/sync-banner.json");

fn never_run() -> HistorySyncStatus {
    HistorySyncStatus {
        state: HistorySyncState::Idle,
        pages: 0,
        events: 0,
        complete: true,
        message: None,
        last_sync_at: None,
    }
}

fn running() -> HistorySyncStatus {
    HistorySyncStatus {
        state: HistorySyncState::Running,
        pages: 3,
        events: 12,
        ..never_run()
    }
}

fn failed() -> HistorySyncStatus {
    HistorySyncStatus {
        state: HistorySyncState::Error,
        message: Some("Steam said no".to_owned()),
        ..never_run()
    }
}

#[wasm_bindgen_test]
async fn it_draws_what_react_draws() {
    let golden = Golden::new(GOLDEN);
    for (name, sync, pending, error) in [
        ("never run", never_run(), false, None),
        ("running", running(), false, None),
        ("failed", failed(), false, None),
        ("request pending", never_run(), true, None),
        ("request failed", never_run(), false, Some("network")),
    ] {
        let sync = Signal::stored(sync);
        let error = error.map(str::to_owned);
        let host = mount(move || {
            view! {
                <SyncBanner
                    sync=sync
                    on_sync=|()| ()
                    request_pending=pending
                    request_error=Signal::stored(error)
                />
            }
        })
        .await;
        golden.assert(name, &host);
    }
}

#[wasm_bindgen_test]
async fn the_button_starts_a_sync_and_is_ignored_while_one_runs() {
    let sync = RwSignal::new(never_run());
    let syncs = RwSignal::new(0);
    let host = mount(move || {
        view! {
            <SyncBanner
                sync=sync
                on_sync=move |()| syncs.update(|syncs| *syncs += 1)
                request_pending=false
            />
        }
    })
    .await;
    let sync_button = button(&host, "Sync history");
    click(&sync_button).await;
    assert_eq!(syncs.get_untracked(), 1);

    sync.set(running());
    click(&sync_button).await;
    assert_eq!(syncs.get_untracked(), 1);
    // The same button, still able to hold focus.
    assert_eq!(sync_button.get_attribute("aria-disabled").unwrap(), "true");
    assert_eq!(text_of(&sync_button), "Syncing");
    assert_eq!(text_of(&find(&host, "[role=status]")), "Syncing history…");

    sync.set(failed());
    click(&sync_button).await;
    assert_eq!(syncs.get_untracked(), 2);
    assert_eq!(text_of(&find(&host, "[role=alert]")), "Steam said no");
}

#[wasm_bindgen_test]
async fn after_a_sync_it_says_when_and_warns_of_a_gap() {
    let synced = |complete| HistorySyncStatus {
        complete,
        // The year is the same in every time zone.
        last_sync_at: Some(1_767_312_000_000),
        ..never_run()
    };
    let sync = RwSignal::new(synced(false));
    let host =
        mount(move || view! { <SyncBanner sync=sync on_sync=|()| () request_pending=false /> })
            .await;
    assert!(shows_text(&host, "Last synced"));
    assert!(shows_text(&host, "2026"));
    assert_eq!(
        host.query_selector_all("p:not([role])").unwrap().length(),
        2
    );
    sync.set(synced(true));
    crate::support::settle().await;
    assert_eq!(
        host.query_selector_all("p:not([role])").unwrap().length(),
        1
    );
    assert!(!exists(&host, "[role=alert]"));
}

use super::config::{
    BUSY_CLASS, ERROR_CLASS, ICON_SIZE, PROGRESS_CLASS, ROOT_CLASS, SPIN_CLASS, STATUS_CLASS,
};
use crate::components::button::Button;
use crate::dom::{aria, browser_date_time};
use crate::icons::{self, Icon};
use crate::view::shown;
use leptos::prelude::*;
use oi_core::cases::types::{HistorySyncState, HistorySyncStatus};
use oi_core::copy::cases::{
    EVENTS_FOUND, FIRST_SYNC_HINT, LAST_SYNC, PARTIAL, SYNC, SYNC_PROGRESS, SYNC_STARTED, SYNCING,
};

/// Progress and the sync button for reading Steam's inventory history.
#[component]
pub fn SyncBanner(
    #[prop(into)] sync: Signal<HistorySyncStatus>,
    #[prop(into)] on_sync: Callback<()>,
    #[prop(into)] request_pending: Signal<bool>,
    #[prop(optional, into)] request_error: MaybeProp<String>,
) -> impl IntoView {
    let state = Memo::new(move |_| sync.read().state);
    let running = move || state.get() == HistorySyncState::Running;
    let failed = move || state.get() == HistorySyncState::Error;
    let busy = Memo::new(move |_| running() || request_pending.get());
    let last_sync_at = Memo::new(move |_| sync.read().last_sync_at);

    let progress = move || {
        let text = move || {
            let HistorySyncStatus { pages, events, .. } = sync.get();
            format!("{SYNCING}… {pages} {SYNC_PROGRESS} · {events} {EVENTS_FOUND}")
        };
        running().then(|| view! { <p class=PROGRESS_CLASS>{text}</p> })
    };
    let sync_error = move || {
        failed().then(|| {
            view! {
                <p role="alert" class=ERROR_CLASS>
                    {move || sync.read().message.clone()}
                </p>
            }
        })
    };
    let request_error = move || {
        shown(request_error).map(|message| {
            view! {
                <p role="alert" class=ERROR_CLASS>
                    {message}
                </p>
            }
        })
    };
    let last_sync = move || {
        let at = last_sync_at
            .get()
            .filter(|_| state.get() == HistorySyncState::Idle)?;
        Some(view! { <p>{format!("{LAST_SYNC} {}", browser_date_time(at))}</p> })
    };
    let first_sync = move || {
        let never = !running() && last_sync_at.get().is_none();
        never.then(|| view! { <p>{FIRST_SYNC_HINT}</p> })
    };
    let partial = move || {
        let gap = !sync.read().complete && last_sync_at.get().is_some() && !running();
        gap.then(|| view! { <p>{PARTIAL}</p> })
    };
    let press = move |_| {
        if !busy.get_untracked() {
            on_sync.run(());
        }
    };
    let spin = Signal::derive(move || {
        let class = if busy.get() { SPIN_CLASS } else { "" };
        class.to_owned()
    });
    view! {
        <div class=ROOT_CLASS>
            <div class=STATUS_CLASS>
                {progress} {sync_error} {request_error} {last_sync} {first_sync} {partial}
            </div>
            <p role="status" class="sr-only">
                {move || busy.get().then_some(SYNC_STARTED)}
            </p>
            // Stays focusable while busy (a disabled button would drop focus to the page); a press
            // is ignored.
            <Button
                small=true
                attr:aria-disabled=move || aria(busy.get())
                class=move || if busy.get() { BUSY_CLASS } else { "" }
                on:click=press
            >
                <Icon icon=&icons::REFRESH_CW size=ICON_SIZE class=spin />
                {move || if busy.get() { SYNCING } else { SYNC }}
            </Button>
        </div>
    }
}

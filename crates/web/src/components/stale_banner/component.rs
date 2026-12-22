use super::config::{
    ICON_CLASS, ICON_SIZE, MESSAGE_CLASS, RECONNECTING, REFRESH_FAILED, RETRY, ROOT_CLASS,
    WRAPPER_CLASS, showing_since,
};
use crate::client::{StaleData, retry_snapshot_connection, use_stale_data};
use crate::components::button::Button;
use crate::components::page_header::restore_focus_to_heading;
use crate::dom::{Guard, after_render, interval, local_date_time, now_ms};
use crate::icons::{self, Icon};
use leptos::ev::FocusEvent;
use leptos::prelude::*;
use oi_core::utils::format::{RELATIVE_TIME_REFRESH_MS, format_relative_time};
use std::time::Duration;

/// Why the screen may be out of date.
const fn message(stale: &StaleData) -> &'static str {
    if stale.reconnecting {
        RECONNECTING
    } else {
        REFRESH_FAILED
    }
}

/// When the oldest data on screen arrived (epoch ms), or `None` when unknown.
fn since(stale: &StaleData) -> Option<i64> {
    let snapshot = stale.last_snapshot_at.filter(|_| stale.reconnecting);
    let loads = stale.stale_loads.iter().map(|load| load.last_success_at);
    loads.chain(snapshot).min()
}

/// Says when the screen shows old data: the live stream dropped, or a refresh failed while the
/// last good data stays up. Retry reconnects and refetches at once without blanking anything.
#[component]
pub fn StaleBanner() -> impl IntoView {
    let stale = use_stale_data();
    let visible = Memo::new(move |_| {
        let stale = stale.read();
        stale.reconnecting || !stale.stale_loads.is_empty()
    });
    // A successful Retry removes the banner and the focused button with it; focus goes to the
    // page heading, just below where the banner was, instead of falling to the page.
    let had_focus = StoredValue::new(false);
    Effect::new(move |_| {
        if !visible.get() && had_focus.get_value() {
            had_focus.set_value(false);
            after_render(|| restore_focus_to_heading(None));
        }
    });
    let on_focus_out = move |event: FocusEvent| {
        if event.related_target().is_some() {
            had_focus.set_value(false);
        }
    };
    let banner = move || {
        visible.get().then(|| {
            view! {
                <div
                    class=WRAPPER_CLASS
                    on:focusin=move |_| had_focus.set_value(true)
                    on:focusout=on_focus_out
                >
                    <Banner stale=stale />
                </div>
            }
        })
    };
    view! {
        // Always mounted, so losing the connection is announced politely.
        <p role="status" class="sr-only">
            {move || visible.get().then(|| message(&stale.read()))}
        </p>
        {banner}
    }
}

/// The visible banner; mounted only while something is stale, so its clock starts fresh.
#[component]
fn Banner(stale: Signal<StaleData>) -> impl IntoView {
    let now = RwSignal::new(now_ms());
    let period = Duration::from_millis(u64::from(RELATIVE_TIME_REFRESH_MS));
    interval(period, move || now.set(now_ms())).until_cleanup();
    let age = move || {
        since(&stale.read()).map(|since| {
            let relative = format_relative_time(since, now.get());
            format!(" {}", showing_since(&local_date_time(since), &relative))
        })
    };
    let retry = move |_| {
        let stale = stale.get_untracked();
        if stale.reconnecting {
            retry_snapshot_connection();
        }
        for load in &stale.stale_loads {
            load.refresh.run(());
        }
    };
    view! {
        <div class=ROOT_CLASS>
            <p class=MESSAGE_CLASS>
                <Icon icon=&icons::CLOUD_OFF size=ICON_SIZE class=ICON_CLASS />
                <span>{move || message(&stale.read())} {age}</span>
            </p>
            <Button small=true on:click=retry>
                <Icon icon=&icons::REFRESH_CW size=ICON_SIZE />
                {RETRY}
            </Button>
        </div>
    }
}

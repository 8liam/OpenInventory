use crate::components::page_header::PageHeader;
use crate::dom::{Guard, interval, now_ms};
use leptos::prelude::*;
use oi_core::copy::dashboard::{prices_from, prices_updated};
use oi_core::utils::format::{RELATIVE_TIME_REFRESH_MS, format_relative_time};
use std::time::Duration;

/// Page header whose "updated N minutes ago" text ticks without re-rendering the page.
#[component]
pub fn UpdatedHeader(
    #[prop(into)] title: Signal<String>,
    /// Epoch ms of the last price update; none falls back to the source-only text.
    #[prop(optional, into)]
    price_updated_at: MaybeProp<i64>,
    #[prop(into)] source: Signal<String>,
    /// The one account the page acts on, shown as a chip beside the title.
    #[prop(optional, into)]
    account: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let now = RwSignal::new(now_ms());
    let period = Duration::from_millis(RELATIVE_TIME_REFRESH_MS.into());
    interval(period, move || now.set(now_ms())).until_cleanup();

    let description = Signal::derive(move || {
        let source = source.read();
        match price_updated_at.get() {
            None | Some(0) => prices_from(&source),
            Some(at) => prices_updated(&format_relative_time(at, now.get()), &source),
        }
    });
    // Without children there must be none: the header draws a box around any it is given.
    match children {
        Some(children) => view! {
            <PageHeader title=title account=account description=description>
                {children()}
            </PageHeader>
        }
        .into_any(),
        None => {
            view! { <PageHeader title=title account=account description=description /> }.into_any()
        }
    }
}

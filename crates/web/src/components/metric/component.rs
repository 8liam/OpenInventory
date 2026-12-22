use super::config::tone_class;
use crate::view::Slot;
use leptos::prelude::*;
use oi_core::cn;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MetricTone {
    #[default]
    Neutral,
    Positive,
    Negative,
}

/// One figure on a card, with a line about it underneath when there is a `detail`.
#[component]
pub fn Metric(
    #[prop(into)] label: Signal<String>,
    #[prop(into)] value: Signal<String>,
    #[prop(optional, into)] detail: MaybeProp<Slot>,
    #[prop(optional, into)] tone: Signal<MetricTone>,
) -> impl IntoView {
    let detail = move || {
        detail.get().map(|detail| {
            view! {
                <p class=move || {
                    cn!("tabular mt-2 text-xs", tone_class(tone.get()))
                }>{detail.render()}</p>
            }
        })
    };
    view! {
        <div class="rounded-lg border bg-card px-4 py-3.5">
            <p class="text-xs text-muted-foreground">{label}</p>
            <p class="figure mt-1.5 text-[28px] leading-none">{value}</p>
            {detail}
        </div>
    }
}

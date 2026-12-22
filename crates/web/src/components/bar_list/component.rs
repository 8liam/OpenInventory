use super::config::{
    BAR_CLASS, COUNT_CLASS, DEFAULT_LIMIT, FALLBACK_COLOR, FIGURES_CLASS, ITEM_CLASS,
    ITEM_DIMMED_CLASS, ITEM_INTERACTIVE_CLASS, LABEL_CLASS, LABEL_GROUP_CLASS, LIST_CLASS,
    ROW_CLASS, SEPARATOR, SEPARATOR_CLASS, SHARE_CLASS, TICK_CLASS, TRACK_CLASS,
};
use crate::dom::percent;
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::items::dashboard_types::Slice;
use oi_core::utils::format::{format_integer, format_money, format_percent_plain};
use oi_core::utils::js_number::sum;

/// `part / whole`, and 0 when there is no whole.
fn share_of(part: f64, whole: f64) -> f64 {
    if whole > 0.0 { part / whole } else { 0.0 }
}

/// Ranked rows: label and value on one line, a thin share bar beneath.
#[component]
pub fn BarList(
    #[prop(into)] slices: Signal<Vec<Slice>>,
    #[prop(into)] currency: Signal<String>,
    #[prop(default = DEFAULT_LIMIT)] limit: usize,
    /// False for count-only data (no money): the count takes the value's place.
    #[prop(default = true)]
    show_value: bool,
    /// The highlighted row (a hovered donut slice); the others dim.
    #[prop(optional, into)]
    active_label: MaybeProp<String>,
    /// Hovering or focusing a row reports its label; makes rows focusable.
    #[prop(optional, into)]
    on_active_change: Option<Callback<Option<String>>>,
) -> impl IntoView {
    let total = Memo::new(move |_| sum(slices.read().iter().map(|slice| slice.value)));
    let max = Memo::new(move |_| {
        let slices = slices.read();
        slices.iter().map(|slice| slice.value).fold(0.0, f64::max)
    });
    let visible = Signal::derive(move || {
        let slices = slices.read();
        slices.iter().take(limit).cloned().collect::<Vec<_>>()
    });
    let separator = || view! { <span class=SEPARATOR_CLASS>{SEPARATOR}</span> };

    let row = move |slice: Signal<Slice>| {
        let label = move || slice.read().label.clone();
        let color = move || {
            slice
                .read()
                .color
                .clone()
                .unwrap_or_else(|| FALLBACK_COLOR.to_owned())
        };
        let count = move || format_integer(f64::from(slice.read().count));
        let dimmed = move || {
            let active = active_label.get();
            active.is_some_and(|active| active != slice.read().label)
        };
        let report = move |label: Option<String>| {
            if let Some(on_active_change) = on_active_change {
                // Removing a focused row fires `focusout` once the callback may be gone.
                on_active_change.try_run(label);
            }
        };
        let enter = move || report(Some(slice.read_untracked().label.clone()));
        view! {
            <li
                class=move || {
                    cn!(
                        ITEM_CLASS,
                        on_active_change.map(|_| ITEM_INTERACTIVE_CLASS),
                        dimmed().then_some(ITEM_DIMMED_CLASS),
                    )
                }
                tabindex=on_active_change.map(|_| "0")
                on:pointerenter=move |_| enter()
                on:pointerleave=move |_| report(None)
                on:focusin=move |_| enter()
                on:focusout=move |_| report(None)
            >
                <div class=ROW_CLASS>
                    <span class=LABEL_GROUP_CLASS>
                        <span aria-hidden="true" class=TICK_CLASS style:background=color></span>
                        <span class=LABEL_CLASS>{label}</span>
                        {show_value
                            .then(|| {
                                view! {
                                    {separator()}
                                    <span class=COUNT_CLASS>{count}</span>
                                }
                            })}
                    </span>
                    <span class=FIGURES_CLASS>
                        {move || {
                            if show_value {
                                format_money(slice.read().value, &currency.read())
                            } else {
                                count()
                            }
                        }}
                        {separator()}
                        <span class=SHARE_CLASS>
                            {move || format_percent_plain(
                                share_of(slice.read().value, total.get()),
                            )}
                        </span>
                    </span>
                </div>
                <div class=TRACK_CLASS>
                    <div
                        class=BAR_CLASS
                        style:width=move || {
                            percent(share_of(slice.read().value, max.get()) * 100.0)
                        }
                        style:background=color
                    ></div>
                </div>
            </li>
        }
    };
    // Labels can repeat in raw data, so the position keeps keys unique.
    let rows = keyed(visible, |index, slice| (index, slice.label.clone()), row);
    view! { <ul class=LIST_CLASS>{rows}</ul> }
}

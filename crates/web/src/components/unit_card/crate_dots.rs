use super::config::{
    CAPACITY, COLUMNS, DOT_RADIUS, DOTS_CLASS, EMPTY_DOT_CLASS, STORED_DOT_CLASS, slots,
};
use crate::dom::{number, use_id};
use leptos::prelude::*;

/// The centre of a dot in its slot.
const CENTRE: &str = "0.5";

/// 1,000 slots as a dot grid, drawn with two patterns instead of a node per slot.
#[component]
pub fn CrateDots(
    /// Items in the unit; slots fill in order.
    #[prop(into)]
    count: Signal<u32>,
) -> impl IntoView {
    let id = use_id();
    let rows = CAPACITY.div_ceil(COLUMNS);
    let used = Memo::new(move |_| count.get().min(CAPACITY));
    let dot = |class: &'static str, pattern_id: String| {
        view! {
            <pattern id=pattern_id width="1" height="1" patternUnits="userSpaceOnUse">
                <circle cx=CENTRE cy=CENTRE r=number(DOT_RADIUS) class=class></circle>
            </pattern>
        }
    };
    let full_rows = move || {
        let rows = used.get() / COLUMNS;
        (rows > 0).then(|| {
            view! { <rect width=COLUMNS height=rows fill=format!("url(#{id}s)")></rect> }
        })
    };
    let partial_row = move || {
        let used = used.get();
        let (full, partial) = (used / COLUMNS, used % COLUMNS);
        (partial > 0).then(|| {
            view! { <rect y=full width=partial height="1" fill=format!("url(#{id}s)")></rect> }
        })
    };
    view! {
        <svg
            viewBox=format!("0 0 {COLUMNS} {rows}")
            class=DOTS_CLASS
            role="img"
            aria-label=move || slots(used.get(), CAPACITY)
        >
            <defs>
                {dot(EMPTY_DOT_CLASS, format!("{id}e"))} {dot(STORED_DOT_CLASS, format!("{id}s"))}
            </defs>
            <rect width=COLUMNS height=rows fill=format!("url(#{id}e)")></rect>
            {full_rows}
            {partial_row}
        </svg>
    }
}

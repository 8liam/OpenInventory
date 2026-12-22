use super::config::{
    CENTER, DIMMED_OPACITY, FADE, FALLBACK_COLOR, FIGURE_CLASS, GAP_PX, LABEL_CLASS, MIN_DASH,
    RADIUS, READOUT_CLASS, SHARE_CLASS, SIZE, START_AT_TOP, STROKE_WIDTH, TOTAL_CLASS, VIEW_BOX,
    VIEW_BOX_SIDE,
};
use crate::dom::{number, px};
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::items::dashboard_types::Slice;
use oi_core::utils::format::{format_money, format_percent_plain};
use oi_core::utils::js_number::sum;
use std::f64::consts::PI;

const CIRCUMFERENCE: f64 = 2.0 * PI * RADIUS;

/// One slice of the ring, with its place on it in percent.
#[derive(Clone, PartialEq)]
struct Segment {
    label: String,
    color: String,
    share: f64,
    start: f64,
}

impl Segment {
    fn dash_array(&self) -> String {
        // The gap in circumference percent, so it measures `GAP_PX` on screen whatever the size.
        let gap = ((GAP_PX * VIEW_BOX_SIDE) / SIZE / CIRCUMFERENCE) * 100.0;
        let dash = (self.share - gap).max(MIN_DASH);
        format!(
            "{} {}",
            number((dash / 100.0) * CIRCUMFERENCE),
            number(CIRCUMFERENCE)
        )
    }

    fn dash_offset(&self) -> String {
        number(-(self.start / 100.0) * CIRCUMFERENCE)
    }
}

fn segments(slices: &[Slice], total: f64) -> Vec<Segment> {
    let mut before = 0.0;
    let segment = |slice: &Slice| {
        let start = (before / total) * 100.0;
        before += slice.value;
        let color = slice.color.clone().filter(|color| !color.is_empty());
        Segment {
            label: slice.label.clone(),
            color: color.unwrap_or_else(|| FALLBACK_COLOR.to_owned()),
            share: (slice.value / total) * 100.0,
            start,
        }
    };
    slices.iter().map(segment).collect()
}

/// Share-of-value donut; hovering a segment swaps the centre readout to that slice.
#[component]
pub fn DonutChart(
    /// Every slice needs a colour; the parent decides the palette.
    #[prop(into)]
    slices: Signal<Vec<Slice>>,
    #[prop(into)] currency: Signal<String>,
    #[prop(into)] total_label: Signal<String>,
    /// Formats the centre value; money in `currency` without it.
    #[prop(optional, into)]
    format_value: Option<Callback<f64, String>>,
    /// A slice highlighted from outside (a hovered legend row); the chart's own hover wins.
    #[prop(optional, into)]
    active_label: MaybeProp<String>,
    /// Reports the slice under the pointer, or none when it leaves.
    #[prop(optional, into)]
    on_active_change: Option<Callback<Option<String>>>,
) -> impl IntoView {
    let own_hover = RwSignal::new(None::<String>);
    // Last hovered slice stays rendered so its readout can fade out after the pointer leaves.
    let last_hover = RwSignal::new(None::<String>);
    let total = Memo::new(move |_| sum(slices.read().iter().map(|slice| slice.value)));
    let hover = Memo::new(move |_| own_hover.get().or_else(|| active_label.get()));
    let is_slice = move |label: &String| slices.read().iter().any(|slice| slice.label == *label);
    let active = Memo::new(move |_| hover.get().is_some_and(|label| is_slice(&label)));
    let shown = Memo::new(move |_| {
        let label = own_hover.get().or_else(|| active_label.get());
        label.or_else(|| last_hover.get()).filter(is_slice)
    });

    let format = move |value: f64| match format_value {
        Some(format_value) => format_value.run(value),
        None => format_money(value, &currency.read()),
    };
    let set_hover = move |label: Option<String>| {
        own_hover.set(label.clone());
        if label.is_some() {
            last_hover.set(label.clone());
        }
        if let Some(on_active_change) = on_active_change {
            on_active_change.run(label);
        }
    };
    let circle = move |segment: Signal<Segment>| {
        let opacity = move || {
            let hover = hover.read();
            let other = hover
                .as_ref()
                .is_some_and(|hover| !hover.is_empty() && *hover != segment.read().label);
            if other { DIMMED_OPACITY } else { "1" }
        };
        view! {
            <circle
                cx=CENTER
                cy=CENTER
                r=RADIUS
                // Set as style, not an attribute: chart colours are CSS (var(), light-dark()).
                style:stroke=move || segment.read().color.clone()
                style:opacity=opacity
                stroke-dasharray=move || segment.read().dash_array()
                stroke-dashoffset=move || segment.read().dash_offset()
                on:pointerenter=move |_| set_hover(Some(segment.read_untracked().label.clone()))
                on:pointerleave=move |_| set_hover(None)
                class="transition-opacity"
            ></circle>
        }
    };
    let ring = Signal::derive(move || segments(&slices.read(), total.get()));
    // A new element for each slice, so its entrance animation runs again.
    let readout = move || {
        shown.get().map(|label| {
            let name = label.clone();
            let value = Memo::new(move |_| {
                let slices = slices.read();
                let slice = slices.iter().find(|slice| slice.label == label);
                slice.map_or(0.0, |slice| slice.value)
            });
            view! {
                <div
                    class=READOUT_CLASS
                    style:opacity=move || if active.get() { "1" } else { "0" }
                    style:transition-duration=FADE
                    style:animation-duration=FADE
                >
                    <span class=LABEL_CLASS>{name}</span>
                    <span class=FIGURE_CLASS>{move || format(value.get())}</span>
                    <span class=SHARE_CLASS>
                        {move || format_percent_plain(value.get() / total.get())}
                    </span>
                </div>
            }
        })
    };
    let has_value = Memo::new(move |_| total.get() > 0.0);
    move || {
        has_value.get().then(|| {
            view! {
                <div class="relative mx-auto" style:width=px(SIZE) style:height=px(SIZE)>
                    <svg
                        viewBox=VIEW_BOX
                        width=SIZE
                        height=SIZE
                        role="img"
                        aria-label=move || total_label.get()
                    >
                        <g transform=START_AT_TOP fill="none" stroke-width=STROKE_WIDTH>
                            {keyed(ring, |index, segment| (index, segment.label.clone()), circle)}
                        </g>
                    </svg>
                    <div
                        class=TOTAL_CLASS
                        style:opacity=move || if active.get() { "0" } else { "1" }
                        style:transition-duration=FADE
                    >
                        <span class=LABEL_CLASS>{total_label}</span>
                        <span class=FIGURE_CLASS>{move || format(total.get())}</span>
                    </div>
                    {readout}
                </div>
            }
        })
    }
}

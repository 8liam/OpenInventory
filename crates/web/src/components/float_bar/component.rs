use super::config::{
    CLIP_CLASS, DIM_CLASS, LABEL, LABEL_CELL_CLASS, LABELS_CLASS, MARKER_CLASS, RANGE_CLASS,
    ROOT_CLASS, TRACK_CLASS, band_class,
};
use crate::dom::{number, percent};
use leptos::prelude::*;
use oi_core::cn;
use oi_core::items::float_bar::{band_width, clamp_to_scale, float_position, float_range_span};
use oi_core::items::float_bar_config::WEAR_BANDS;

const WHOLE: f64 = 100.0;

/// A 0..1 wear scale split into the CS wear bands, with the skin's own range shaded and the float
/// marked.
#[component]
pub fn FloatBar(
    /// The item's exact float.
    #[prop(into)]
    value: Signal<f64>,
    /// The skin's own float bounds; the range is left unshaded when either is missing.
    #[prop(optional, into)]
    min_wear: MaybeProp<f64>,
    #[prop(optional, into)] max_wear: MaybeProp<f64>,
    /// Spoken name for the bar, e.g. the float and its wear.
    #[prop(into)]
    value_text: Signal<String>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let range = Memo::new(move |_| float_range_span(min_wear.get(), max_wear.get()));
    let clamped = move || clamp_to_scale(value.get());
    let segments = WEAR_BANDS.map(|band| {
        view! { <span class=band_class(band.id) style:width=percent(band_width(&band))></span> }
    });
    let labels = WEAR_BANDS.map(|band| {
        view! {
            <span class=LABEL_CELL_CLASS style:width=percent(band_width(&band))>
                {band.short}
            </span>
        }
    });
    let outside = move || {
        range.get().map(|range| {
            let after = percent(WHOLE - range.end);
            view! {
                <span class=DIM_CLASS style:left="0" style:width=percent(range.start)></span>
                <span class=DIM_CLASS style:right="0" style:width=after></span>
            }
        })
    };
    let inside = move || {
        range.get().map(|range| {
            let width = percent(range.end - range.start);
            view! {
                <span class=RANGE_CLASS style:left=percent(range.start) style:width=width></span>
            }
        })
    };
    view! {
        <div class=move || cn!(ROOT_CLASS, class.get())>
            <div
                role="meter"
                aria-label=LABEL
                aria-valuemin="0"
                aria-valuemax="1"
                aria-valuenow=move || number(clamped())
                aria-valuetext=value_text
                class=TRACK_CLASS
            >
                <div class=CLIP_CLASS>{segments} {outside}</div>
                {inside}
                <span
                    class=MARKER_CLASS
                    style:left=move || percent(float_position(clamped()))
                ></span>
            </div>
            <div aria-hidden="true" class=LABELS_CLASS>
                {labels}
            </div>
        </div>
    }
}

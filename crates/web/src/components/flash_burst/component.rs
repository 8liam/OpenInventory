use super::config::{
    CENTER, CORE_CLASS, CORE_RADIUS, RAY_COUNT, RAY_INNER, RAY_LONG, RAY_OPACITY, RAY_SHORT,
    RAY_WIDTH_LONG, RAY_WIDTH_SHORT, RAYS_CLASS, STOPS, StopColor, VIEW_BOX, WHITE,
};
use crate::dom::{number, use_id};
use leptos::prelude::*;
use oi_core::theme::ThemeVariant;
use std::f64::consts::TAU;

/// The flash of a going-off flashbang, in a theme's accent and primary colours.
#[component]
pub fn FlashBurst(
    #[prop(into)] variant: Signal<&'static ThemeVariant>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = use_id();
    let color = move |source| match source {
        StopColor::White => WHITE,
        StopColor::Accent => variant.get().accent,
        StopColor::Primary => variant.get().primary,
    };
    let stops = STOPS.map(|stop| {
        view! {
            <stop
                offset=stop.offset
                stop-color=move || color(stop.color)
                stop-opacity=stop.opacity
            ></stop>
        }
    });
    let rays = (0..RAY_COUNT).map(|index| {
        let angle = f64::from(index) / f64::from(RAY_COUNT) * TAU;
        let (reach, width, source) = if index % 2 == 0 {
            (RAY_LONG, RAY_WIDTH_LONG, StopColor::Primary)
        } else {
            (RAY_SHORT, RAY_WIDTH_SHORT, StopColor::Accent)
        };
        view! {
            <line
                x1=number(CENTER + angle.cos() * RAY_INNER)
                y1=number(CENTER + angle.sin() * RAY_INNER)
                x2=number(CENTER + angle.cos() * reach)
                y2=number(CENTER + angle.sin() * reach)
                stroke=move || color(source)
                stroke-width=width
                stroke-linecap="round"
                opacity=RAY_OPACITY
            ></line>
        }
    });
    view! {
        <svg viewBox=VIEW_BOX class=move || class.get() aria-hidden="true">
            <defs>
                <radialGradient id=id>{stops.collect_view()}</radialGradient>
            </defs>
            <g class=RAYS_CLASS>{rays.collect_view()}</g>
            <circle
                class=CORE_CLASS
                cx=CENTER
                cy=CENTER
                r=CORE_RADIUS
                fill=format!("url(#{id})")
            ></circle>
        </svg>
    }
}

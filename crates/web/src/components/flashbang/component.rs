use super::config::{
    BLACK, CAP_EDGES, CAPS, DEFAULT_ANGLE, EDGE_LINE_OPACITY, GLINT_OFFSET, GLINT_OPACITY,
    GLINT_RADIUS, HEAD, HEIGHT, HOLE_INNER, HOLE_RADIUS, HOLES, OFFSET, OUTLINE_OPACITY,
    PIN_STROKE, PIVOT, RING_STROKE, SHADE_BAND, SHADE_CAP, SHADE_CAP_EDGE, SHADE_DARK, SHADE_HEAD,
    SHADE_INK, SHADE_LIT, SPOON, SPOON_OUTLINE_STROKE, SPOON_STROKE, STAMP_OPACITY, STAMPS,
    VIEW_BOX, WHITE, WIDTH,
};
use crate::dom::{number, use_id};
use leptos::prelude::*;
use oi_core::theme::ThemeVariant;
use oi_core::utils::css_color::mix_colors;

/// A CS flashbang painted from a theme variant: the tube and caps take the primary, the ring band
/// the accent, the vent holes the surface colour, and the head, spoon and ring the text colour.
#[component]
pub fn Flashbang(
    /// The grenade is painted in this theme variant's colours.
    #[prop(into)]
    variant: Signal<&'static ThemeVariant>,
    /// Tilt in degrees; the art is drawn upright.
    #[prop(into, default = DEFAULT_ANGLE.into())]
    angle: Signal<f64>,
    #[prop(optional, into)] class: MaybeProp<String>,
) -> impl IntoView {
    let id = use_id();
    let transform = move || {
        format!(
            "translate({OFFSET}) rotate({} {PIVOT})",
            number(angle.get())
        )
    };
    let tube = format!("url(#{id}-tube)");
    let cap = format!("url(#{id}-cap)");

    let text = move || variant.get().foreground;
    let accent = move || variant.get().accent;
    let body = move || variant.get().primary;
    let shaded = move |percent| move || mix_colors(body(), BLACK, percent);
    let lit = move || mix_colors(body(), WHITE, SHADE_LIT);
    let ink = move || mix_colors(text(), "transparent", SHADE_INK);
    let band_edge = move || mix_colors(accent(), BLACK, SHADE_BAND);
    let head = move || mix_colors(text(), BLACK, SHADE_HEAD);

    let holes = HOLES.map(|(x, y)| {
        let (dx, dy) = GLINT_OFFSET;
        view! {
            <g>
                <circle cx=x cy=y r=HOLE_RADIUS style:fill=shaded(SHADE_INK)></circle>
                <circle cx=x cy=y r=HOLE_INNER style:fill=move || variant.get().card></circle>
                <circle
                    cx=number(x + dx)
                    cy=number(y + dy)
                    r=GLINT_RADIUS
                    style:fill=accent
                    style:opacity=GLINT_OPACITY
                ></circle>
            </g>
        }
    });
    let caps = CAPS.map(|path| view! { <path d=path fill=cap.clone() style:stroke=ink></path> });
    let cap_edges = CAP_EDGES.map(|(x, y1, y2)| {
        view! {
            <line
                x1=x
                x2=x
                y1=y1
                y2=y2
                style:stroke=BLACK
                style:stroke-opacity=EDGE_LINE_OPACITY
            ></line>
        }
    });
    let stamps = STAMPS.map(|(x, y, width)| {
        view! {
            <rect
                x=x
                y=y
                width=width
                height="2"
                rx="1"
                style:fill=text
                style:opacity=STAMP_OPACITY
            ></rect>
        }
    });
    view! {
        <svg
            viewBox=VIEW_BOX
            width=WIDTH
            height=HEIGHT
            class=move || class.get()
            aria-hidden="true"
        >
            <defs>
                <linearGradient id=format!("{id}-tube") x1="0" x2="1">
                    <stop offset="0" style:stop-color=lit></stop>
                    <stop offset=".28" style:stop-color=body></stop>
                    <stop offset="1" style:stop-color=shaded(SHADE_DARK)></stop>
                </linearGradient>
                <linearGradient id=format!("{id}-cap") x1="0" x2="1">
                    <stop offset="0" style:stop-color=shaded(SHADE_CAP_EDGE)></stop>
                    <stop offset="1" style:stop-color=shaded(SHADE_CAP)></stop>
                </linearGradient>
            </defs>
            <g transform=transform>
                <rect x="36" y="50" width="40" height="100" fill=tube></rect>
                {holes.collect_view()}
                <rect
                    x="33"
                    y="85"
                    width="46"
                    height="13"
                    radius="2"
                    rx="2"
                    style:fill=accent
                    style:stroke=band_edge
                ></rect>
                {caps.collect_view()}
                {cap_edges.collect_view()}
                {stamps.collect_view()}
                <path d=HEAD style:fill=head></path>
                <rect x="62" y="3" width="13" height="8" radius="3" rx="3" style:fill=head></rect>
                <path
                    d=SPOON
                    fill="none"
                    stroke-width=SPOON_OUTLINE_STROKE
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    style:stroke=BLACK
                    style:stroke-opacity=OUTLINE_OPACITY
                ></path>
                <path
                    d=SPOON
                    fill="none"
                    stroke-width=SPOON_STROKE
                    stroke-linecap="round"
                    stroke-linejoin="round"
                    style:stroke=text
                ></path>
                <line
                    x1="74"
                    y1="16"
                    x2="92"
                    y2="12"
                    stroke-width=PIN_STROKE
                    stroke-linecap="round"
                    style:stroke=text
                ></line>
                <circle
                    cx="106"
                    cy="24"
                    r="14"
                    fill="none"
                    stroke-width=RING_STROKE
                    style:stroke=text
                ></circle>
            </g>
        </svg>
    }
}

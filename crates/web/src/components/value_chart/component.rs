use super::config::{
    AREA_COLOR, AREA_OPACITY, AXIS_CLASS, AXIS_COLOR, AXIS_FONT_SIZE, CROSSHAIR_COLOR, DOT_FILL,
    DOT_RADIUS, GRID_COLOR, HEIGHT, LABEL, LINE_COLOR, PADDING_LEFT, PADDING_TOP, STROKE_WIDTH,
    TOOLTIP_CLASS, TOOLTIP_DATE_CLASS, TOOLTIP_GAP, TOOLTIP_MARGIN, TOOLTIP_VALUE_CLASS,
    X_LABEL_GAP, Y_LABEL_GAP,
};
use super::plot::{ChartPoint, PLOT_HEIGHT, Plot, TimeLabels, XTick, YTick, hairline};
use crate::dom::{Guard, local_date, local_date_time, number, observe_resize, px};
use crate::signals::set_if_new;
use leptos::ev::PointerEvent;
use leptos::html;
use leptos::prelude::*;
use oi_core::utils::format::format_money;
use oi_core::utils::smooth_path::PlotPoint;
use wasm_bindgen::JsCast;
use web_sys::Element;

const TIME_LABELS: TimeLabels = TimeLabels {
    date: local_date,
    date_time: local_date_time,
};

/// The point under the pointer, and where it is drawn.
#[derive(Clone, Copy, PartialEq)]
struct Active {
    point: ChartPoint,
    dot: PlotPoint,
}

/// Dependency-free SVG area chart in the spec-sheet style: an accent-ink line over a flat lime
/// wash, hairline grid, mono axis labels and a crosshair on hover. The line stays the accent:
/// gains and losses are read from the change line, with a sign.
#[component]
pub fn ValueChart(
    #[prop(into)] points: Signal<Vec<ChartPoint>>,
    #[prop(into)] currency: Signal<String>,
) -> impl IntoView {
    let wrap = NodeRef::<html::Div>::new();
    let width = RwSignal::new(0.0);
    let hover = RwSignal::new(None::<usize>);
    Effect::new(move |_| {
        if let Some(wrap) = wrap.get() {
            let measured = wrap.clone();
            observe_resize(&wrap, move || {
                set_if_new(width, measured.get_bounding_client_rect().width().floor());
            })
            .until_cleanup();
        }
    });

    let plot =
        Memo::new(move |_| Plot::new(&points.read(), width.get(), &currency.read(), &TIME_LABELS));
    let drawn = Memo::new(move |_| plot.read().is_some());
    let active = Memo::new(move |_| {
        let index = hover.get()?;
        Some(Active {
            point: *points.read().get(index)?,
            dot: *plot.read().as_ref()?.dots.get(index)?,
        })
    });
    let on_move = move |event: PointerEvent| {
        let target = event.current_target();
        let Some(chart) = target.and_then(|target| target.dyn_into::<Element>().ok()) else {
            return;
        };
        let offset = f64::from(event.client_x()) - chart.get_bounding_client_rect().left();
        let points = points.read_untracked();
        if let Some(plot) = plot.read_untracked().as_ref() {
            set_if_new(hover, Some(plot.nearest(&points, offset)));
        }
    };
    let picture = move || {
        let plot = plot.read();
        plot.as_ref().map(|plot| {
            let right = PADDING_LEFT + plot.inner_width;
            view! {
                {plot.y_ticks.iter().map(|tick| grid_line(tick, right)).collect_view()}
                {plot.x_ticks.iter().map(date_label).collect_view()}
                <path d=plot.area.clone() fill=AREA_COLOR fill-opacity=AREA_OPACITY></path>
                <path
                    d=plot.line.clone()
                    fill="none"
                    stroke=LINE_COLOR
                    stroke-width=STROKE_WIDTH
                    stroke-linejoin="round"
                    stroke-linecap="round"
                ></path>
            }
        })
    };
    let marker = move || match active.get() {
        Some(Active { dot, .. }) => Some(crosshair(dot).into_any()),
        None => {
            let plot = plot.read();
            let last = plot.as_ref().and_then(|plot| plot.dots.last());
            last.map(|&last| dot(last).into_any())
        }
    };
    let chart = move || {
        drawn.get().then(|| {
            view! {
                <svg
                    width=move || width.get()
                    height=HEIGHT
                    on:pointermove=on_move
                    on:pointerleave=move |_| hover.set(None)
                    role="img"
                    aria-label=LABEL
                    class="touch-pan-y"
                >
                    {picture}
                    {marker}
                </svg>
            }
        })
    };
    let tooltip = move || {
        active.get().map(|Active { point, dot }| {
            let left = dot.x.max(TOOLTIP_MARGIN).min(width.get() - TOOLTIP_MARGIN);
            view! {
                <div
                    class=TOOLTIP_CLASS
                    style:left=px(left)
                    style:top=px(dot.y - TOOLTIP_GAP)
                    style:transform="translate(-50%, -100%)"
                >
                    <p class=TOOLTIP_VALUE_CLASS>{format_money(point.value, &currency.read())}</p>
                    <p class=TOOLTIP_DATE_CLASS>{local_date_time(point.taken_at)}</p>
                </div>
            }
        })
    };
    view! {
        <div node_ref=wrap class="relative w-full">
            {chart}
            {tooltip}
        </div>
    }
}

fn grid_line(tick: &YTick, right: f64) -> impl IntoView + use<> {
    let y = number(tick.y);
    view! {
        <g>
            <line
                x1=PADDING_LEFT
                x2=right
                y1=y.clone()
                y2=y.clone()
                stroke=GRID_COLOR
                shape-rendering="crispEdges"
            ></line>
            <text
                x=PADDING_LEFT - Y_LABEL_GAP
                y=y
                text-anchor="end"
                dominant-baseline="middle"
                font-size=AXIS_FONT_SIZE
                fill=AXIS_COLOR
                class=AXIS_CLASS
            >
                {tick.label.clone()}
            </text>
        </g>
    }
}

fn date_label(tick: &XTick) -> impl IntoView + use<> {
    view! {
        <text
            x=number(tick.x)
            y=HEIGHT - X_LABEL_GAP
            text-anchor=tick.anchor
            font-size=AXIS_FONT_SIZE
            fill=AXIS_COLOR
            class=AXIS_CLASS
        >
            {tick.label.clone()}
        </text>
    }
}

fn dot(PlotPoint { x, y }: PlotPoint) -> impl IntoView {
    view! {
        <circle
            cx=number(x)
            cy=number(y)
            r=DOT_RADIUS
            fill=DOT_FILL
            stroke=LINE_COLOR
            stroke-width=STROKE_WIDTH
        ></circle>
    }
}

fn crosshair(at: PlotPoint) -> impl IntoView {
    let x = number(hairline(at.x));
    view! {
        <g>
            <line
                x1=x.clone()
                x2=x
                y1=PADDING_TOP
                y2=PADDING_TOP + PLOT_HEIGHT
                stroke=CROSSHAIR_COLOR
                shape-rendering="crispEdges"
            ></line>
            {dot(at)}
        </g>
    }
}

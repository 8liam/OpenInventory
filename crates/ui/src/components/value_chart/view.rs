use super::config::{
    AXIS_BASELINE, AXIS_FONT_SIZE, AXIS_LINE, AXIS_MIDDLE, DATE_BOX, HEIGHT, LABEL, PADDING_LEFT,
    TOOLTIP_BOX, TOOLTIP_GAP, TOOLTIP_MARGIN, X_LABEL_GAP, Y_LABEL_GAP,
};
use super::draw::{at, draw};
use super::plot::{ChartPoint, Plot, TickAnchor, XTick, YTick};
use crate::components::text::text;
use crate::platform::local_date_time;
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, FontWeight, Pixels, Role, Stateful, canvas, div, prelude::*, px, relative};
use oi_core::utils::format::format_money;
use oi_core::utils::smooth_path::PlotPoint;
use std::rc::Rc;

/// The chart at the width its plot was made for. `active` is the point under the pointer.
pub fn value_chart(
    plot: Rc<Plot>,
    active: Option<ChartPoint>,
    dot: Option<PlotPoint>,
    width: Pixels,
    currency: &str,
    cx: &App,
) -> Stateful<Div> {
    let colors = colors(cx);
    let amounts = plot.y_ticks.iter().map(amount_label);
    let dates = plot.x_ticks.iter().map(date_label);
    let axes = div()
        .mono()
        .tabular()
        .text_size(px(AXIS_FONT_SIZE))
        .line_height(px(AXIS_LINE))
        .whitespace_nowrap()
        .text_color(colors.muted_foreground)
        .children(amounts)
        .children(dates);
    let tooltip = active
        .zip(dot)
        .map(|(point, dot)| tooltip(point, dot, width, currency, cx));
    let picture = canvas(
        |_, _, _| (),
        move |bounds, (), window, _| draw(&plot, dot, bounds, colors, window),
    );
    div()
        .id("value-chart")
        .role(Role::Image)
        .aria_label(LABEL)
        .relative()
        .w(width)
        .h(px(HEIGHT))
        .child(picture.absolute().size_full())
        .child(axes)
        .children(tooltip)
}

fn amount_label(tick: &YTick) -> Div {
    text(tick.label.clone())
        .absolute()
        .left_0()
        .top(at(tick.y) - px(AXIS_MIDDLE))
        .w(at(PADDING_LEFT) - px(Y_LABEL_GAP))
        .text_right()
}

fn date_label(tick: &XTick) -> Div {
    let label = text(tick.label.clone());
    let line = div()
        .absolute()
        .flex()
        .top(px(HEIGHT - X_LABEL_GAP - AXIS_BASELINE))
        .w(px(DATE_BOX));
    let x = at(tick.x);
    match tick.anchor {
        TickAnchor::Start => line.left(x),
        TickAnchor::Middle => line.left(x - px(DATE_BOX / 2.0)).justify_center(),
        TickAnchor::End => line.left(x - px(DATE_BOX)).justify_end(),
    }
    .child(label)
}

fn tooltip(point: ChartPoint, dot: PlotPoint, width: Pixels, currency: &str, cx: &App) -> Div {
    let colors = colors(cx);
    let margin = px(TOOLTIP_MARGIN);
    let middle = at(dot.x).max(margin).min(width - margin);
    let card = div()
        .rounded_md()
        .border_1()
        .border_color(colors.border_strong)
        .bg(colors.card)
        .px(px(8.0))
        .py(px(6.0))
        .whitespace_nowrap()
        .child(
            text(format_money(point.value, currency))
                .type_xs()
                .mono()
                .font_weight(FontWeight::MEDIUM),
        )
        .child(
            text(local_date_time(point.taken_at, cx))
                .text_size(px(11.0))
                .line_height(relative(1.45))
                .text_color(colors.muted_foreground),
        );
    // A box around the middle, because the tooltip's own width is not known here.
    div()
        .absolute()
        .flex()
        .justify_center()
        .left(middle - px(TOOLTIP_BOX / 2.0))
        .w(px(TOOLTIP_BOX))
        .bottom(px(HEIGHT) - at(dot.y) + px(TOOLTIP_GAP))
        .child(card)
}

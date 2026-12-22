use super::figures::Figures;
use super::skeleton::Skeleton;
use super::text::{text, truncated};
use crate::theme::{Theme, TypeScale, colors};
use gpui::{App, Div, Hsla, Pixels, Stateful, div, prelude::*, px, relative};
use oi_core::items::dashboard_types::Slice;
use oi_core::utils::format::{format_integer, format_percent_plain};

const TICK_SIDE: Pixels = px(8.0);
const BAR_HEIGHT: Pixels = px(6.0);
const BAR_RADIUS: Pixels = px(1.0);
const SHARE_WIDTH: Pixels = px(44.0);
const DIMMED_OPACITY: f32 = 0.6;
const TEXT_LINE: f32 = 19.0;

/// `part / whole`, and 0 when there is no whole.
fn share_of(part: f64, whole: f64) -> f64 {
    if whole > 0.0 { part / whole } else { 0.0 }
}

pub fn bar_list(cx: &App) -> Div {
    div().border_t_1().border_color(colors(cx).border_strong)
}

fn row(cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .border_b_1()
        .border_color(colors(cx).border)
        .px(px(4.0))
        .py(px(8.0))
}

/// Ranked rows for [`bar_list`]: label and value on one line, a thin share bar beneath. The
/// caller adds what the pointer does. A count is the value itself, so it is not said twice.
#[expect(clippy::cast_possible_truncation, reason = "a part of a width")]
pub fn bar_rows(
    slices: &[Slice],
    highlight: Option<&str>,
    figures: Figures<'_>,
    cx: &App,
) -> Vec<Stateful<Div>> {
    let theme = cx.global::<Theme>();
    let colors = theme.colors;
    let total: f64 = slices.iter().map(|slice| slice.value).sum();
    let largest = slices.iter().map(|slice| slice.value).fold(0.0, f64::max);
    let row = |(index, slice): (usize, &Slice)| {
        let color = theme.chart_color(slice.color.as_deref());
        let count = matches!(figures, Figures::Money(_)).then(|| {
            text(format_integer(slice.count.into()))
                .flex_none()
                .type_xs()
                .tabular()
                .text_color(colors.muted_foreground)
        });
        let label = div()
            .flex()
            .min_w(px(0.0))
            .items_center()
            .gap(px(6.0))
            .child(
                div()
                    .flex_none()
                    .size(TICK_SIDE)
                    .rounded(BAR_RADIUS)
                    .bg(color),
            )
            .child(truncated(slice.label.clone()))
            .children(count);
        let values = div()
            .flex()
            .flex_none()
            .type_xs()
            .mono()
            .child(text(figures.format(slice.value)))
            .child(
                text(format_percent_plain(share_of(slice.value, total)))
                    .ml(px(8.0))
                    .w(SHARE_WIDTH)
                    .text_right()
                    .text_color(colors.muted_foreground),
            );
        row(cx)
            .id(("bar", index))
            .when(highlight.is_some_and(|label| label != slice.label), |row| {
                row.opacity(DIMMED_OPACITY)
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(label)
                    .child(values),
            )
            .child(bar(
                share_of(slice.value, largest) as f32,
                color,
                colors.border,
            ))
    };
    slices.iter().enumerate().map(row).collect()
}

/// A hairline track with the bar on it.
fn bar(share: f32, color: Hsla, track: Hsla) -> Div {
    div()
        .relative()
        .flex()
        .items_center()
        .h(BAR_HEIGHT)
        .child(div().absolute().left_0().right_0().h(px(1.0)).bg(track))
        .child(
            div()
                .h_full()
                .w(relative(share))
                .rounded(BAR_RADIUS)
                .bg(color),
        )
}

pub fn bar_list_skeleton(rows: usize, skeleton: Skeleton, cx: &App) -> Div {
    let block = |width| skeleton.block(px(width), px(TEXT_LINE));
    let rows = (0..rows).map(|_| {
        row(cx)
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(block(96.0))
                    .child(block(112.0)),
            )
            .child(div().h(BAR_HEIGHT).bg(skeleton.color()))
    });
    bar_list(cx).children(rows)
}

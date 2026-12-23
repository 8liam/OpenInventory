use super::icon::icon;
use super::text::text;
use crate::assets::icons;
use crate::theme::{TypeScale, colors, fonts};
use gpui::{App, Div, div, prelude::*, px};
use oi_core::copy::dashboard::change::{DAY, MONTH, WEEK};
use oi_core::items::dashboard_types::ValueChange;
use oi_core::utils::format::format_signed_money;

const ARROW_SIZE: f32 = 12.0;

/// Value movement over each known window: a sign, an arrow and a period, so it never depends on
/// the colour alone.
pub fn change_line(change: ValueChange, currency: &str, cx: &App) -> Div {
    let colors = colors(cx);
    let entry = |(label, value): (&'static str, Option<f64>)| {
        let value = value?;
        let (arrow, tone) = if value >= 0.0 {
            (icons::UP, colors.success)
        } else {
            (icons::DOWN, colors.destructive)
        };
        let label = text(label)
            .font_family(fonts::SANS)
            .text_color(colors.muted_foreground);
        let entry = div()
            .flex()
            .items_center()
            .gap(px(4.0))
            .mono()
            .text_color(tone)
            .child(icon(arrow, ARROW_SIZE, tone))
            .child(text(format_signed_money(value, currency)))
            .child(label);
        Some(entry)
    };
    let windows = [
        (DAY, change.day),
        (WEEK, change.week),
        (MONTH, change.month),
    ];
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(20.0))
        .gap_y(px(4.0))
        .children(windows.into_iter().filter_map(entry))
}

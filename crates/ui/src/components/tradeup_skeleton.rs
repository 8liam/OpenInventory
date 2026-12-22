use super::item_cell::PICTURE_SIDE;
use super::panel::{card, panel};
use super::skeleton::{Skeleton, loading_region};
use super::text::{paragraph, text};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{App, Div, Stateful, Window, div, prelude::*, px};
use oi_core::copy::tradeup::{
    AVERAGE_FLOAT, EXPECTED_RETURN, EXPECTED_VALUE, FORMULA_NOTE, INPUT_COST, INPUTS, OUTCOMES,
};
use oi_core::tradeup::config::INPUT_COUNT;

const FIGURES: [&str; 4] = [INPUT_COST, AVERAGE_FLOAT, EXPECTED_VALUE, EXPECTED_RETURN];
const COLUMNS: u16 = 4;
const NARROW_COLUMNS: u16 = 2;
/// How many outcomes there are varies; this is a typical spread.
const OUTCOME_ROWS: u32 = 6;
const OUTCOME_SIDE: f32 = 40.0;
const INPUT_PRICE: f32 = 56.0;
const OUTCOME_PRICE: f32 = 96.0;

/// The calculator while it loads: its real labels, and placeholders for every figure and row.
pub fn tradeup_skeleton(skeleton: Skeleton, window: &Window, cx: &App) -> Stateful<Div> {
    let muted = colors(cx).muted_foreground;
    let figures = FIGURES.map(|label| {
        card(cx)
            .px(px(16.0))
            .py(px(14.0))
            .child(paragraph(label, None).type_xs().text_color(muted))
            .child(skeleton.block(px(112.0), px(22.0)).mt(px(4.0)))
    });
    let columns = if Viewport::of(window).is_large_up() {
        COLUMNS
    } else {
        NARROW_COLUMNS
    };
    let figures = div()
        .grid()
        .grid_cols(columns)
        .gap(px(12.0))
        .children(figures);
    let inputs = rows(skeleton, INPUT_COUNT, PICTURE_SIDE, INPUT_PRICE);
    let outcomes = rows(skeleton, OUTCOME_ROWS, OUTCOME_SIDE, OUTCOME_PRICE);
    let panels = div()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(panel(INPUTS, inputs, cx))
        .child(panel(OUTCOMES, outcomes, cx));
    let note = text(FORMULA_NOTE).whitespace_normal();
    loading_region(
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(figures)
            .child(note.type_xs().text_color(muted))
            .child(panels),
    )
}

fn rows(skeleton: Skeleton, count: u32, side: f32, price: f32) -> Div {
    let rows = (0..count).map(|_| {
        let names = div()
            .child(skeleton.block(px(64.0), px(11.0)).mb(px(2.0)))
            .child(skeleton.block(px(160.0), px(16.0)));
        let item = div()
            .flex()
            .min_w(px(0.0))
            .items_center()
            .gap(px(12.0))
            .child(skeleton.block(px(side), px(side)).rounded_md())
            .child(names);
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(item)
            .child(skeleton.block(px(price), px(16.0)))
    });
    div().flex().flex_col().gap(px(8.0)).children(rows)
}

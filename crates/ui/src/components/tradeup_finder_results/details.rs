use super::contract::{grouped_inputs, outcomes};
use crate::components::button::small_button;
use crate::components::text::text;
use crate::components::tradeup_item_tile::{Tile, tile_grid};
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, Window, div, prelude::*, px};
use oi_core::items::tradeup_types::TradeUpFinderResult;
use oi_core::tradeup::page_config::labels::{INPUTS, OPEN, OUTCOMES};

pub const PADDING: f32 = 16.0;

/// What an open contract shows: its inputs, what they can turn into, and the way to the calculator.
pub fn details(
    contract: &TradeUpFinderResult,
    currency: &str,
    width: f32,
    open: impl Fn(&mut Window, &mut App) + 'static,
    window: &Window,
    cx: &App,
) -> Div {
    let colors = colors(cx);
    let section = |title: &'static str, tiles: Vec<Tile>| {
        let title = text(title).mb(px(8.0)).type_xs();
        div()
            .child(title.text_color(colors.muted_foreground))
            .child(tile_grid(
                tiles,
                currency,
                width - 2.0 * PADDING,
                window,
                cx,
            ))
    };
    let inputs = grouped_inputs(&contract.inputs).into_iter();
    let inputs = inputs.map(|(item, count)| Tile::input(item, count));
    let outcomes = outcomes(contract).iter();
    let outcomes = outcomes.map(|item| Tile::outcome(item, contract.input_cost));
    let button = small_button("open", OPEN, false, cx)
        .child(text(OPEN))
        .on_click(move |_, window, cx| open(window, cx));
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .border_b_1()
        .border_color(colors.border)
        .p(px(PADDING))
        .child(section(INPUTS, inputs.collect()))
        .child(section(OUTCOMES, outcomes.collect()))
        .child(div().flex().child(button))
}

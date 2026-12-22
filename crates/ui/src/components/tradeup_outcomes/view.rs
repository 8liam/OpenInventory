use super::columns::{Need, column_widths};
use crate::components::holdings::text_width;
use crate::components::item_label::{
    Item, ItemLabel, NameFit, item_label, split_item_name, unbroken_parts,
};
use crate::components::panel::card;
use crate::components::text::{paragraph, text};
use crate::theme::{TypeScale, colors, tabular_features};
use crate::viewport::Viewport;
use gpui::{App, Div, FontFeatures, Pixels, Role, Stateful, Window, div, prelude::*, px};
use oi_core::copy::common::EMPTY;
use oi_core::items::tradeup_types::{TradeUpOdds, TradeUpOutcome};
use oi_core::tradeup::page_config::labels::{ODDS, OUTCOMES, PRICE, PROFIT};
use oi_core::utils::format::{format_chance, format_money};

const PICTURE_SIDE: f32 = 32.0;
const PADDING: f32 = 16.0;
const BORDER: f32 = 1.0;
const HEAD_HEIGHT: Pixels = px(36.0);
const HEAD_SIZE: Pixels = px(12.0);
const TEXT_SIZE: Pixels = px(14.0);
const WEAPON_SIZE: Pixels = px(11.0);
/// How much wider spaced capitals are than plain ones.
const WEAPON_SPREAD: f32 = 1.05;
const HEADINGS: [&str; 4] = [OUTCOMES, ODDS, PRICE, PROFIT];

impl From<&TradeUpOutcome> for Item {
    fn from(outcome: &TradeUpOutcome) -> Self {
        Self {
            name: outcome.name.clone().into(),
            image_url: outcome.image_url.clone().map(Into::into),
            rarity: outcome.rarity_color.clone().map(Into::into),
        }
    }
}

/// An outcome with its numbers written out.
struct Row {
    item: Item,
    figures: [String; 3],
}

impl Row {
    fn new(outcome: &TradeUpOutcome, odds: &TradeUpOdds) -> Self {
        let money = |amount: Option<f64>| match amount {
            Some(amount) => format_money(amount, &odds.currency),
            None => EMPTY.to_owned(),
        };
        let profit = outcome.price.map(|price| price - odds.input_cost);
        Self {
            item: Item::from(outcome),
            figures: [
                format_chance(outcome.probability),
                money(outcome.price),
                money(profit),
            ],
        }
    }
}

/// The widest part that stays on one line, and the whole text on one line.
fn words_need(words: &str, size: Pixels, window: &Window) -> Need {
    let width = |words: &str| text_width(words, size, FontFeatures::default(), window).ceil();
    let parts = unbroken_parts(words)
        .into_iter()
        .map(|(part, _)| width(part));
    Need {
        least: parts.fold(0.0, f32::max),
        most: width(words),
    }
}

fn widths(rows: &[Row], width: f32, window: &Window) -> [f32; 4] {
    let figure = |figure: &str| {
        let width = text_width(figure, TEXT_SIZE, tabular_features(), window).ceil();
        Need {
            least: width,
            most: width,
        }
    };
    let name = |row: &Row| {
        let (weapon, skin) = split_item_name(&row.item.name);
        let weapon = weapon.unwrap_or_default().to_uppercase();
        let weapon = words_need(&weapon, WEAPON_SIZE, window);
        let weapon = Need {
            least: weapon.least * WEAPON_SPREAD,
            most: weapon.most * WEAPON_SPREAD,
        };
        let name = words_need(skin, TEXT_SIZE, window).and(weapon);
        name.wider(PICTURE_SIDE + ItemLabel::GAP)
    };
    let mut needs = HEADINGS.map(|heading| words_need(heading, HEAD_SIZE, window));
    for row in rows {
        needs[0] = needs[0].and(name(row));
        for (need, own) in needs[1..].iter_mut().zip(&row.figures) {
            *need = need.and(figure(own));
        }
    }
    column_widths(needs.map(|need| need.wider(2.0 * PADDING)), width)
}

/// Every item the picked skins can turn into, with its odds and what it would earn.
pub fn tradeup_outcomes(odds: &TradeUpOdds, window: &Window, cx: &App) -> Stateful<Div> {
    let colors = colors(cx);
    let rows = odds.outcomes.iter();
    let rows: Vec<_> = rows.map(|outcome| Row::new(outcome, odds)).collect();
    let room = f32::from(Viewport::of(window).content_width()) - 2.0 * BORDER;
    let widths = widths(&rows, room, window);
    let cell = |column: usize, role| {
        div()
            .id(column)
            .role(role)
            .flex_none()
            .w(px(widths[column]))
            .px(px(PADDING))
    };
    let headings = (0..HEADINGS.len()).map(|column| {
        let heading = paragraph(HEADINGS[column], None);
        cell(column, Role::ColumnHeader).child(heading)
    });
    let head = div()
        .id("head")
        .role(Role::Row)
        .flex()
        .items_center()
        .min_h(HEAD_HEIGHT)
        .border_b_1()
        .border_color(colors.border)
        .type_xs()
        .text_color(colors.muted_foreground)
        .children(headings);
    let last = rows.len().saturating_sub(1);
    let rows = rows.into_iter().enumerate().map(|(index, row)| {
        let label = item_label(row.item, PICTURE_SIDE, NameFit::Wrap, cx);
        let figures = row.figures.into_iter().zip(1..);
        let figures =
            figures.map(|(figure, column)| cell(column, Role::Cell).child(text(figure).tabular()));
        div()
            .id(("outcome", index))
            .role(Role::Row)
            .flex()
            .items_center()
            .when(index < last, |row| {
                row.border_b_1().border_color(colors.border)
            })
            .hover(|style| style.bg(colors.muted))
            .child(cell(0, Role::Cell).py(px(6.0)).child(label))
            .children(figures)
    });
    let table = div()
        .id("table")
        .role(Role::Table)
        .aria_label(OUTCOMES)
        .w(px(widths.iter().sum()))
        .child(head)
        .children(rows);
    card(cx)
        .id("outcomes")
        .overflow_x_scroll()
        .type_sm()
        .child(table)
}

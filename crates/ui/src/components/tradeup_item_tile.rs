use super::icon::icon;
use super::item_thumb::{ItemThumb, ThumbSize};
use super::text::{text, truncated};
use crate::assets::icons;
use crate::theme::{Theme, TypeScale};
use crate::viewport::Viewport;
use gpui::{App, Div, FontWeight, SharedString, Window, div, prelude::*, px, relative};
use oi_core::copy::common::EMPTY;
use oi_core::items::tradeup_types::TradeUpOutcome;
use oi_core::items::types::ItemView;
use oi_core::utils::format::{format_chance, format_money, format_signed_money};

const MIN_WIDTH: f32 = 128.0;
const LARGE_MIN_WIDTH: f32 = 176.0;
const GAP: f32 = 8.0;
const BORDER: f32 = 1.0;
const ICON_SIZE: f32 = 11.0;

/// An input or a possible outcome of a contract.
pub struct Tile {
    pub name: SharedString,
    pub image_url: Option<SharedString>,
    pub rarity: Option<SharedString>,
    pub price: Option<f64>,
    pub kind: TileKind,
}

#[derive(Clone, Copy)]
pub enum TileKind {
    /// How many of it go into the contract.
    Input { count: usize },
    /// The chance of getting it, and what the contract costs: with that the tile says what getting
    /// this item would earn or lose.
    Outcome { probability: f64, input_cost: f64 },
}

impl Tile {
    pub fn input(item: &ItemView, count: usize) -> Self {
        Self {
            name: item.name.clone().into(),
            image_url: item.image_url.clone().map(Into::into),
            rarity: item.rarity_color.clone().map(Into::into),
            price: item.price,
            kind: TileKind::Input { count },
        }
    }

    pub fn outcome(item: &TradeUpOutcome, input_cost: f64) -> Self {
        Self {
            name: item.name.clone().into(),
            image_url: item.image_url.clone().map(Into::into),
            rarity: item.rarity_color.clone().map(Into::into),
            price: item.price,
            kind: TileKind::Outcome {
                probability: item.probability,
                input_cost,
            },
        }
    }

    fn element(self, currency: &str, width: f32, cx: &App) -> Div {
        let theme = cx.global::<Theme>();
        let colors = theme.colors;
        let rarity = theme.thumb_colors(self.rarity.as_deref()).rarity;
        let rarity = rarity.map(|color| {
            let key = div().absolute().left_0().top(px(12.0)).h(px(56.0));
            key.w(px(2.0)).bg(color)
        });
        let price = self
            .price
            .map_or_else(|| EMPTY.to_owned(), |price| format_money(price, currency));
        let (count, chance, bar) = match self.kind {
            TileKind::Input { count } => (Some(text(format!("×{count}"))), None, None),
            TileKind::Outcome { probability, .. } => (
                None,
                Some(text(format_chance(probability)).tabular()),
                Some(chance_bar(probability, theme)),
            ),
        };
        let profit = self
            .profit()
            .map(|profit| profit_line(profit, currency, theme));
        div()
            .relative()
            .min_w(px(0.0))
            .overflow_hidden()
            .rounded_md()
            .border(px(BORDER))
            .border_color(colors.control)
            .bg(colors.card)
            .child(ItemThumb {
                url: self.image_url,
                rarity: self.rarity,
                size: ThumbSize::Tile {
                    width: width - 2.0 * BORDER,
                },
            })
            .children(rarity)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .border_t_1()
                    .border_color(colors.border)
                    .p(px(8.0))
                    .type_xs()
                    .child(truncated(self.name).font_weight(FontWeight::MEDIUM))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .justify_between()
                            .gap(px(4.0))
                            .mono()
                            .tabular()
                            .child(text(price))
                            .children(count.map(|count| count.text_color(colors.muted_foreground))),
                    )
                    .children(chance.map(|chance| chance.text_color(colors.muted_foreground)))
                    .children(profit),
            )
            .children(bar)
    }

    fn profit(&self) -> Option<f64> {
        match self.kind {
            TileKind::Input { .. } => None,
            TileKind::Outcome { input_cost, .. } => self.price.map(|price| price - input_cost),
        }
    }
}

/// The arrow says the same as the colour.
fn profit_line(profit: f64, currency: &str, theme: &Theme) -> Div {
    let (arrow, color) = if profit >= 0.0 {
        (icons::UP, theme.colors.success)
    } else {
        (icons::DOWN, theme.colors.destructive)
    };
    div()
        .flex()
        .items_center()
        .gap(px(2.0))
        // The browser puts it on the text's baseline, which leaves this much below.
        .pb(px(2.0))
        .mono()
        .text_color(color)
        .child(icon(arrow, ICON_SIZE, color))
        .child(text(format_signed_money(profit, currency)))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a part of the tile's width"
)]
fn chance_bar(probability: f64, theme: &Theme) -> Div {
    let [_, _, fill, ..] = theme.wear_fills();
    let filled = div().h_full().w(relative(probability as f32)).bg(fill);
    div().h(px(4.0)).bg(theme.colors.muted).child(filled)
}

/// As many tiles beside each other as fit into `width`, all as wide as each other.
pub fn tile_grid(
    tiles: impl IntoIterator<Item = Tile>,
    currency: &str,
    width: f32,
    window: &Window,
    cx: &App,
) -> Div {
    let least = if Viewport::of(window).is_large_up() {
        LARGE_MIN_WIDTH
    } else {
        MIN_WIDTH
    };
    let columns = columns(width, least);
    let gaps = GAP * f32::from(columns - 1);
    let tile_width = (width - gaps) / f32::from(columns);
    let tiles = tiles.into_iter();
    div()
        .grid()
        .grid_cols(columns)
        .gap(px(GAP))
        .children(tiles.map(|tile| tile.element(currency, tile_width, cx)))
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a few dozen at most, and at least one"
)]
fn columns(width: f32, least: f32) -> u16 {
    ((width + GAP) / (least + GAP)).floor().max(1.0) as u16
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn as_many_tiles_as_fit() {
        assert_eq!(columns(1134.0, LARGE_MIN_WIDTH), 6);
        assert_eq!(columns(324.0, MIN_WIDTH), 2);
        assert_eq!(columns(264.0, MIN_WIDTH), 2);
        assert_eq!(columns(263.0, MIN_WIDTH), 1);
        assert_eq!(columns(20.0, MIN_WIDTH), 1);
    }

    #[test]
    fn an_outcome_without_a_price_earns_nothing_known() {
        let tile = |price, kind| Tile {
            name: "AWP | Worm God".into(),
            image_url: None,
            rarity: None,
            price,
            kind,
        };
        let outcome = TileKind::Outcome {
            probability: 0.25,
            input_cost: 3.0,
        };
        assert_eq!(tile(Some(2.0), outcome).profit(), Some(-1.0));
        assert_eq!(tile(None, outcome).profit(), None);
        assert_eq!(tile(Some(2.0), TileKind::Input { count: 1 }).profit(), None);
    }
}

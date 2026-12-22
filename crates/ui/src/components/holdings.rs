//! The items worth the most: a table, or a list on a phone.

use super::button::focus_ring;
use super::item_label::{Item, NameFit, item_label, split_item_name};
use super::skeleton::Skeleton;
use super::text::text;
use crate::state::AppState;
use crate::theme::{TypeScale, colors, fonts, tabular_features};
use crate::viewport::Viewport;
use gpui::{
    App, Div, Entity, Font, FontFeatures, FontWeight, Pixels, Role, SharedString, Stateful,
    TextAlign, TextRun, Window, div, font, prelude::*, px,
};
use oi_core::copy::dashboard::holdings_columns as copy;
use oi_core::items::dashboard_types::Holding;
use oi_core::storage::config::dashboard::TOP_HOLDING_COUNT;
use oi_core::utils::format::{format_integer, format_money};

const THUMB_SIDE: f32 = 40.0;
const LABEL_GAP: f32 = 12.0;
const BODY_SIZE: Pixels = px(13.0);
const HEAD_SIZE: Pixels = px(12.0);
const WEAPON_SIZE: Pixels = px(11.0);
/// How much wider spaced capitals are than plain ones.
const WEAPON_SPREAD: f32 = 1.05;

/// A holding with its numbers written out.
struct Row {
    item: Item,
    count: String,
    unit: String,
    total: String,
}

impl Row {
    fn new(holding: &Holding, currency: &str) -> Self {
        Self {
            item: Item::from(holding),
            count: format_integer(holding.count.into()),
            unit: format_money(holding.unit_price, currency),
            total: format_money(holding.total_value, currency),
        }
    }
}

impl From<&Holding> for Item {
    fn from(holding: &Holding) -> Self {
        Self {
            name: holding.name.clone().into(),
            image_url: holding.image_url.clone().map(SharedString::from),
            rarity: holding.rarity_color.clone().map(SharedString::from),
        }
    }
}

/// An item that opens the Items page, searched for `search`, when pressed.
pub fn item_link(
    id: (&'static str, usize),
    item: Item,
    search: SharedString,
    side: f32,
    fit: NameFit,
    app: &Entity<AppState>,
    cx: &App,
) -> Stateful<Div> {
    let app = app.clone();
    let link = div()
        .id(id)
        .role(Role::Link)
        .aria_label(item.name.clone())
        .tab_index(0)
        .min_w(px(0.0))
        .rounded_sm()
        .cursor_pointer()
        .child(item_label(item, side, fit, cx))
        .on_click(move |_, _, cx| {
            app.update(cx, |app, cx| app.open_items(search.clone(), cx));
        });
    focus_ring(link, colors(cx))
}

pub fn holdings(holdings: &[Holding], app: &Entity<AppState>, window: &Window, cx: &App) -> Div {
    let currency = app.read(cx).currency();
    let rows: Vec<Row> = holdings
        .iter()
        .map(|holding| Row::new(holding, currency))
        .collect();
    if Viewport::of(window).is_small_up() {
        table(rows, app, window, cx)
    } else {
        list(rows, app, cx)
    }
}

fn list(rows: Vec<Row>, app: &Entity<AppState>, cx: &App) -> Div {
    let colors = colors(cx);
    let last = rows.len().saturating_sub(1);
    let figure = |label: &'static str, value: String| {
        div()
            .flex()
            .gap(px(4.0))
            .child(text(label).text_color(colors.muted_foreground))
            .child(text(value).tabular())
    };
    let rows = rows.into_iter().enumerate().map(|(index, row)| {
        let search = row.item.name.clone();
        div()
            .when(index > 0, |item| {
                item.pt(px(12.0)).border_t_1().border_color(colors.border)
            })
            .when(index < last, |item| item.pb(px(12.0)))
            .child(item_link(
                ("holding", index),
                row.item,
                search,
                THUMB_SIDE,
                NameFit::Wrap,
                app,
                cx,
            ))
            .child(
                div()
                    .flex()
                    .justify_between()
                    .mt(px(8.0))
                    .type_xs()
                    .child(figure(copy::QTY, row.count))
                    .child(figure(copy::UNIT, row.unit)),
            )
            .child(
                figure(copy::TOTAL, row.total)
                    .mt(px(4.0))
                    .justify_end()
                    .type_sm(),
            )
    });
    div().children(rows)
}

/// How wide the columns would like to be. A browser's table layout hands out the spare width in
/// proportion to that, and so do these.
#[derive(Clone, Copy)]
struct Columns([f32; 4]);

impl Columns {
    fn of(rows: &[Row], window: &Window) -> Self {
        let wide = |content: &str, size| text_width(content, size, FontFeatures::default(), window);
        let figure = |content: &str| text_width(content, BODY_SIZE, tabular_features(), window);
        let widest = |head, cells: &dyn Fn(&Row) -> f32| {
            let widths = rows.iter().map(cells);
            widths.fold(wide(head, HEAD_SIZE), f32::max)
        };
        let label = |row: &Row| {
            let (weapon, skin) = split_item_name(&row.item.name);
            let weapon = weapon.unwrap_or_default().to_uppercase();
            let name = wide(&weapon, WEAPON_SIZE) * WEAPON_SPREAD;
            THUMB_SIDE + LABEL_GAP + name.max(wide(skin, BODY_SIZE)).ceil()
        };
        Self([
            widest(copy::ITEM, &label),
            widest(copy::QTY, &|row| figure(&row.count)),
            widest(copy::UNIT, &|row| figure(&row.unit)),
            widest(copy::TOTAL, &|row| figure(&row.total)),
        ])
    }

    /// The column's box; only the item's name gives way when there is too little room.
    fn cell(self, index: usize) -> Div {
        let width = self.0[index];
        let cell = div().flex_basis(px(width)).flex_grow(width);
        if index == 0 {
            cell.flex_shrink_1().min_w(px(0.0))
        } else {
            cell.flex_shrink_0().text_align(TextAlign::Right)
        }
    }
}

/// How wide `content` is on one line of the interface font.
pub fn text_width(content: &str, size: Pixels, features: FontFeatures, window: &Window) -> f32 {
    let run = TextRun {
        len: content.len(),
        font: Font {
            features,
            ..font(fonts::SANS)
        },
        color: gpui::black(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    let line = window
        .text_system()
        .shape_line(content.to_owned().into(), size, &[run], None);
    f32::from(line.width())
}

fn head(columns: Columns, cx: &App) -> Div {
    let names = [copy::ITEM, copy::QTY, copy::UNIT, copy::TOTAL];
    div()
        .flex()
        .pb(px(8.0))
        .type_xs()
        .text_color(colors(cx).muted_foreground)
        .children((0..names.len()).map(|index| columns.cell(index).child(text(names[index]))))
}

fn table(rows: Vec<Row>, app: &Entity<AppState>, window: &Window, cx: &App) -> Div {
    let colors = colors(cx);
    let columns = Columns::of(&rows, window);
    let fit = if Viewport::of(window).is_medium_up() {
        NameFit::Single
    } else {
        NameFit::Double
    };
    let rows = rows.into_iter().enumerate().map(|(index, row)| {
        let search = row.item.name.clone();
        let label = item_link(
            ("holding", index),
            row.item,
            search,
            THUMB_SIDE,
            fit,
            app,
            cx,
        );
        let muted = |column, value: String| {
            let cell = columns.cell(column).child(text(value).tabular());
            cell.text_color(colors.muted_foreground)
        };
        table_row(cx)
            .child(columns.cell(0).child(label))
            .child(muted(1, row.count))
            .child(muted(2, row.unit))
            .child(columns.cell(3).child(text(row.total).tabular()))
    });
    div().child(head(columns, cx)).children(rows)
}

fn table_row(cx: &App) -> Div {
    div()
        .flex()
        .items_center()
        .py(px(8.0))
        .border_t_1()
        .border_color(colors(cx).border)
}

/// The table's own headings over placeholder rows.
pub fn holdings_skeleton(skeleton: Skeleton, window: &Window, cx: &App) -> Div {
    let thumb = || {
        let side = px(THUMB_SIDE);
        skeleton.block(side, side).rounded_md()
    };
    let block = |width, height| skeleton.block(px(width), px(height));
    if !Viewport::of(window).is_small_up() {
        let colors = colors(cx);
        return div().children((0..TOP_HOLDING_COUNT).map(|index| {
            let names = div()
                .child(block(96.0, 12.0).mb(px(4.0)))
                .child(block(160.0, 16.0));
            div()
                .when(index > 0, |item| {
                    item.pt(px(12.0)).border_t_1().border_color(colors.border)
                })
                .when(index + 1 < TOP_HOLDING_COUNT, |item| item.pb(px(12.0)))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.0))
                        .child(thumb())
                        .child(names),
                )
                .child(
                    div()
                        .flex()
                        .justify_between()
                        .mt(px(8.0))
                        .child(block(48.0, 12.0))
                        .child(block(96.0, 12.0)),
                )
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .mt(px(4.0))
                        .child(block(112.0, 16.0)),
                )
        }));
    }
    const NAME: f32 = 176.0;
    const MONEY: f32 = 62.0;
    let columns = Columns([THUMB_SIDE + LABEL_GAP + NAME, 20.0, MONEY, MONEY]);
    let number = |column: usize, width| {
        let cell = columns.cell(column).flex().justify_end();
        cell.child(block(width, 16.0))
    };
    let rows = (0..TOP_HOLDING_COUNT).map(|_| {
        let names = div()
            .child(block(64.0, 11.0).mb(px(2.0)))
            .child(block(NAME, 16.0));
        let label = div().flex().items_center().gap(px(LABEL_GAP));
        table_row(cx)
            .child(columns.cell(0).child(label.child(thumb()).child(names)))
            .child(number(1, 12.0))
            .child(number(2, MONEY))
            .child(number(3, MONEY))
    });
    div()
        .child(head(columns, cx).font_weight(FontWeight::NORMAL))
        .children(rows)
}

//! The columns of the item table.

use super::data_table::{Column, Columns, Compact, Sort, SortValue, Track};
use super::highlight_disclosure::HighlightDisclosure;
use super::inspect_button::{INSPECT, inspect_button};
use super::item_action::ItemContext;
use super::item_cell::{compact_item_cell, item_cell};
use super::item_sort::{item_sort_value, sort_options};
use super::text::{text, truncated};
use crate::theme::{colors, fonts};
use gpui::{App, Div, SharedString, div, prelude::*};
use oi_core::copy::{accounts, common, item_columns, item_grid_card, items};
use oi_core::items::attached_value::attached_charms_value;
use oi_core::items::item_sort_config::{ITEM_SORT_LABEL, ItemSortField, SortDirection};
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::format::{format_float, format_money};
use std::sync::Arc;

pub const ROW_HEIGHT: f32 = 64.0;
/// A compact row is higher: the name may take two lines above the detail line and the button.
const COMPACT_ROW_HEIGHT: f32 = 104.0;
/// With the owner's line, when items of several accounts are in one list.
const COMPACT_ACCOUNT_ROW_HEIGHT: f32 = 120.0;
pub const INITIAL_SORT: Sort = Sort {
    column: ItemSortField::Price.as_str(),
    direction: SortDirection::Desc,
};

/// The minimums keep prices and floats whole. When they do not all fit, Type goes first, then
/// Location, then Account.
pub mod tracks {
    use super::Track;

    pub const ITEM: Track = Track::share(4.0, 208.0);
    pub const COMPACT_ITEM: Track = Track::share(1.0, 0.0);
    pub const ACCOUNT: Track = Track::share(1.3, 112.0).optional(3);
    pub const LOCATION: Track = Track::share(1.6, 96.0).optional(2);
    pub const TYPE: Track = Track::share(1.2, 80.0).optional(1);
    pub const FLOAT: Track = Track::share(0.9, 64.0);
    pub const HIGHLIGHTS: Track = Track::share(0.7, 76.0);
    pub const PRICE: Track = Track::share(0.9, 96.0);
    pub const COMPACT_PRICE: Track = Track::fixed(92.0);
    pub const INSPECT: Track = Track::fixed(24.0);
}

pub const fn compact_row_height(has_accounts: bool) -> f32 {
    if has_accounts {
        COMPACT_ACCOUNT_ROW_HEIGHT
    } else {
        COMPACT_ROW_HEIGHT
    }
}

type ItemColumn = Column<ListedItem>;

pub fn item_columns(context: &ItemContext) -> Columns<ListedItem> {
    let has_accounts = context.account_names.is_some();
    let columns = [
        Some(sorted(item(context), ItemSortField::Item, context)),
        has_accounts.then(|| account(context)),
        context.show_location.then(location),
        Some(kind()),
        Some(sorted(float(), ItemSortField::Float, context)),
        Some(sorted(
            highlights(context),
            ItemSortField::Highlights,
            context,
        )),
        Some(sorted(
            price(context, tracks::PRICE),
            ItemSortField::Price,
            context,
        )),
        Some(inspect(context)),
    ];
    let compact = Compact {
        columns: vec![
            compact_item(context),
            // The menu says "Price" already.
            price(context, tracks::COMPACT_PRICE).hidden_header(),
            inspect(context),
        ],
        row_height: compact_row_height(has_accounts),
        sort_options: sort_options(),
        sort_label: ITEM_SORT_LABEL,
    };
    Columns {
        full: columns.into_iter().flatten().collect(),
        compact: Some(compact),
    }
}

fn sorted(column: ItemColumn, field: ItemSortField, context: &ItemContext) -> ItemColumn {
    let threshold = context.threshold;
    column.sorted_by(move |item| item_sort_value(item, field, threshold))
}

fn quiet(words: impl Into<SharedString>, cx: &App) -> Div {
    truncated(words).text_color(colors(cx).muted_foreground)
}

fn item(context: &ItemContext) -> ItemColumn {
    let context = context.clone();
    let id = ItemSortField::Item.as_str();
    Column::new(
        id,
        item_columns::ITEM,
        tracks::ITEM,
        move |item, width, _, cx| item_cell(item, &context, width, cx),
    )
}

fn compact_item(context: &ItemContext) -> ItemColumn {
    let context = context.clone();
    let id = ItemSortField::Item.as_str();
    let track = tracks::COMPACT_ITEM;
    Column::new(id, item_columns::ITEM, track, move |item, _, window, cx| {
        compact_item_cell(item, &context, window, cx)
    })
}

fn account(context: &ItemContext) -> ItemColumn {
    let (shown, by) = (context.clone(), context.clone());
    let cell = move |item: &Arc<ListedItem>, _, _: &mut _, cx: &mut App| {
        let name = shown.account_name(item).cloned().unwrap_or_default();
        quiet(name, cx)
    };
    Column::new("account", accounts::COLUMN, tracks::ACCOUNT, cell).sorted_by(move |item| {
        let name = by.account_name(item).map(ToString::to_string);
        name.map_or(SortValue::Missing, |name| SortValue::Text(name.into()))
    })
}

fn location() -> ItemColumn {
    let cell =
        |item: &Arc<ListedItem>, _, _: &mut _, cx: &mut App| quiet(item.location_name.clone(), cx);
    Column::new("location", item_columns::LOCATION, tracks::LOCATION, cell)
        .sorted_by(|item| item.location_name.as_str().into())
}

fn kind() -> ItemColumn {
    let cell =
        |item: &Arc<ListedItem>, _, _: &mut _, cx: &mut App| quiet(item.category.clone(), cx);
    Column::new("type", item_columns::TYPE, tracks::TYPE, cell)
        .sorted_by(|item| item.category.as_str().into())
}

fn float() -> ItemColumn {
    let id = ItemSortField::Float.as_str();
    Column::new(
        id,
        item_columns::FLOAT,
        tracks::FLOAT,
        |item: &Arc<ListedItem>, _, _, _| {
            text(
                item.wear
                    .map_or_else(|| common::EMPTY.to_owned(), format_float),
            )
        },
    )
    .right()
}

/// Its button opens every reason.
fn highlights(context: &ItemContext) -> ItemColumn {
    let threshold = context.threshold;
    let id = ItemSortField::Highlights.as_str();
    Column::new(
        id,
        items::HIGHLIGHTS,
        tracks::HIGHLIGHTS,
        move |item, _, _, _| {
            let disclosure = HighlightDisclosure {
                item: Arc::clone(item),
                threshold,
                shows_count: false,
            };
            // The panel is not made of numbers, unlike the rest of the column.
            div()
                .flex()
                .justify_end()
                .font_family(fonts::SANS)
                .child(disclosure)
        },
    )
    .right()
}

fn price(context: &ItemContext, track: Track) -> ItemColumn {
    let context = context.clone();
    let id = ItemSortField::Price.as_str();
    Column::new(
        id,
        item_columns::PRICE,
        track,
        move |item: &Arc<ListedItem>, _, _, cx| {
            let currency = &context.currency;
            let price = item.price.map(|price| format_money(price, currency));
            let charms = attached_charms_value(item).map(|value| {
                let value = format_money(value, currency);
                text(format!("{}{value}", item_grid_card::CHARMS_VALUE_PREFIX))
                    .text_color(colors(cx).muted_foreground)
            });
            div()
                .child(text(price.unwrap_or_else(|| common::EMPTY.to_owned())))
                .children(charms)
        },
    )
    .right()
}

fn inspect(context: &ItemContext) -> ItemColumn {
    let context = context.clone();
    Column::new(
        "inspect",
        INSPECT,
        tracks::INSPECT,
        move |item, _, _, cx| {
            div()
                .flex()
                .justify_end()
                .children(inspect_button(item, &context, cx))
        },
    )
    .right()
    .hidden_header()
}

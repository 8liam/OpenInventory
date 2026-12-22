use super::change::WatchlistChange;
use super::config::{
    COMPACT_ROW_HEIGHT, ICON_SIZE, REMOVE_SIDE, REMOVING_OPACITY, SORT_OPTIONS, THUMB_SIDE, ids,
    tracks,
};
use super::view::WatchlistTable;
use crate::assets::icons;
use crate::components::button::pressable;
use crate::components::data_table::{Column, Columns, Compact, SortValue, Track};
use crate::components::icon::icon;
use crate::components::item_label::{Item, ItemLabel, NameFit};
use crate::components::text::text;
use crate::components::tooltip::Tooltip;
use crate::theme::{TypeScale, colors, fonts, tabular_features};
use gpui::{App, Div, SharedString, Stateful, WeakEntity, Window, div, prelude::*, px};
use oi_core::copy::{common, watchlist as copy};
use oi_core::utils::format::{format_integer, format_money, format_percent, format_signed_money};
use oi_core::watchlist::types::WatchlistEntry;
use std::sync::Arc;

pub struct WatchRow {
    pub entry: WatchlistEntry,
    pub change: WatchlistChange,
    /// What the prices are in.
    pub currency: SharedString,
    /// Until the list without it arrives.
    pub is_removing: bool,
}

impl WatchRow {
    pub fn key(&self) -> &str {
        &self.entry.item.market_hash_name
    }
}

type WatchColumn = Column<WatchRow>;

pub fn watchlist_columns(table: &WeakEntity<WatchlistTable>) -> Columns<WatchRow> {
    let compact = Compact {
        columns: vec![
            compact_item(),
            // The menu says "Price" already.
            price(tracks::COMPACT_PRICE).hidden_header(),
            remove(table.clone()),
        ],
        row_height: COMPACT_ROW_HEIGHT,
        sort_options: SORT_OPTIONS.to_vec(),
        sort_label: copy::SORT_LABEL,
    };
    let price = price(tracks::PRICE).sorted_by(|row| row.entry.item.price.into());
    Columns {
        full: vec![item(), price, change(), owned(), remove(table.clone())],
        compact: Some(compact),
    }
}

fn label(row: &WatchRow) -> ItemLabel {
    ItemLabel::new(Item::from(&row.entry.item), THUMB_SIDE, NameFit::Single)
}

fn item() -> WatchColumn {
    let header = copy::columns::ITEM;
    Column::new(ids::ITEM, header, tracks::ITEM, |row, _, _, cx| {
        label(row).element(cx)
    })
    .sorted_by(|row| row.key().into())
}

fn compact_item() -> WatchColumn {
    let cell = |row: &Arc<WatchRow>, _, window: &mut Window, cx: &mut App| {
        let mut label = label(row).compact_on_narrow(window);
        let change = change_cell(row, cx).mt(px(4.0)).type_xs();
        label.below.push(change.into_any_element());
        label.element(cx)
    };
    Column::new(ids::ITEM, copy::columns::ITEM, tracks::COMPACT_ITEM, cell)
        .sorted_by(|row| row.key().into())
}

fn price(track: Track) -> WatchColumn {
    let cell = |row: &Arc<WatchRow>, _, _: &mut Window, _: &mut App| {
        let price = row.entry.item.price;
        text(price.map_or_else(
            || common::EMPTY.to_owned(),
            |price| format_money(price, &row.currency),
        ))
    };
    Column::new(ids::PRICE, copy::columns::PRICE, track, cell).right()
}

fn change() -> WatchColumn {
    let header = copy::columns::CHANGE;
    Column::new(ids::CHANGE, header, tracks::CHANGE, |row, _, _, cx| {
        change_cell(row, cx).justify_end()
    })
    .right()
    .sorted_by(|row| row.change.amount().into())
}

/// The sign and the arrow say which way, so it never depends on the colour alone.
fn change_cell(row: &WatchRow, cx: &App) -> Div {
    let colors = colors(cx);
    let line = div().flex().items_center().gap(px(4.0));
    let (amount, ratio) = match &row.change {
        WatchlistChange::Known { amount, ratio } => (*amount, *ratio),
        WatchlistChange::Unknown { reason } => {
            let dash = text(common::EMPTY).text_color(colors.muted_foreground);
            return line.child(Tooltip::new("unknown-change", reason.clone()).child(dash));
        }
    };
    let (arrow, tone) = if amount >= 0.0 {
        (icons::UP, colors.success)
    } else {
        (icons::DOWN, colors.destructive)
    };
    let ratio = ratio.map(|ratio| {
        text(format_percent(ratio))
            .font_family(fonts::SANS)
            .text_color(colors.muted_foreground)
    });
    line.mono()
        .font_features(tabular_features())
        .text_color(tone)
        .child(icon(arrow, ICON_SIZE, tone))
        .child(text(format_signed_money(amount, &row.currency)))
        .children(ratio)
}

fn owned() -> WatchColumn {
    let header = copy::columns::OWNED;
    Column::new(
        ids::OWNED,
        header,
        tracks::OWNED,
        |row: &Arc<WatchRow>, _, _, cx| {
            let count = f64::from(row.entry.owned_count);
            text(format_integer(count)).text_color(colors(cx).muted_foreground)
        },
    )
    .right()
    .sorted_by(|row| SortValue::Number(row.entry.owned_count.into()))
}

fn remove(table: WeakEntity<WatchlistTable>) -> WatchColumn {
    let header = copy::columns::ACTIONS;
    Column::new(ids::REMOVE, header, tracks::REMOVE, move |row, _, _, cx| {
        let button = remove_button(row, table.clone(), cx);
        div().flex().justify_end().child(button)
    })
    .right()
    .hidden_header()
}

fn remove_button(
    row: &Arc<WatchRow>,
    table: WeakEntity<WatchlistTable>,
    cx: &App,
) -> Stateful<Div> {
    const GROUP: &str = "remove";
    let colors = colors(cx);
    let label = copy::remove_aria(row.key());
    let selector = format!("text:{label}");
    let cross = icon(icons::X, ICON_SIZE, colors.muted_foreground);
    let button = pressable(GROUP, label, cx)
        .debug_selector(|| selector)
        .group(GROUP)
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(REMOVE_SIDE)
        .rounded(px(4.0));
    if row.is_removing {
        return button
            .opacity(REMOVING_OPACITY)
            .tab_stop(false)
            .cursor_default()
            .child(cross);
    }
    let row = Arc::clone(row);
    button
        .hover(|style| style.bg(colors.muted))
        .child(cross.group_hover(GROUP, |style| style.text_color(colors.foreground)))
        .on_click(move |_, _, cx| {
            // The table is gone when this fails, and its rows with it.
            let _ = table.update(cx, |table, cx| table.remove(row.key(), cx));
        })
}

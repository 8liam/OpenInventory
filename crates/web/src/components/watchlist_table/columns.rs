use super::change::WatchlistChange;
use super::config::{
    CHANGE_CLASS, CHANGE_COLUMN, CHANGE_TRACK, COMPACT_DETAIL_CLASS, DOWN_CLASS, ICON_SIZE,
    ITEM_NARROW_TRACK, ITEM_TRACK, NARROW_ROW_HEIGHT, OWNED_CLASS, OWNED_TRACK, PRICE_COLUMN,
    PRICE_NARROW_TRACK, PRICE_TRACK, RATIO_CLASS, REMOVE_BUTTON_CLASS, REMOVE_TRACK, SORT_OPTIONS,
    THUMB_SIZE, UNKNOWN_CLASS, UP_CLASS,
};
use super::rows::WatchRow;
use crate::components::data_table::{DataTableColumn, DataTableCompact, Track};
use crate::components::item_label::{ItemLabel, NameFit};
use crate::icons::{self, Icon};
use leptos::prelude::*;
use oi_core::cn;
use oi_core::copy::common::EMPTY;
use oi_core::copy::watchlist::{REMOVE, SORT_LABEL, columns, remove_aria};
use oi_core::utils::format::{format_integer, format_money, format_percent, format_signed_money};
use std::sync::Arc;

type Column = DataTableColumn<WatchRow>;

pub fn wide_columns(on_remove: Callback<Arc<WatchRow>>) -> Vec<Column> {
    let item = Column::new("item", columns::ITEM, ITEM_TRACK, |row| {
        view! {
            <ItemLabel
                name=row.name().to_owned()
                image_url=row.entry.item.image_url.clone()
                rarity_color=row.entry.item.rarity_color.clone()
                size=THUMB_SIZE
                name_fit=NameFit::Single
            />
        }
    });
    let change = Column::new(CHANGE_COLUMN, columns::CHANGE, CHANGE_TRACK, |row| {
        change_cell(row)
    });
    let owned = Column::new("owned", columns::OWNED, OWNED_TRACK, |row| {
        let count = format_integer(row.entry.owned_count.into());
        view! { <span class=OWNED_CLASS>{count}</span> }
    });
    vec![
        item.sorted_by(|row| row.name().to_owned()),
        price_column(PRICE_TRACK).sorted_by(|row| row.entry.item.price),
        change.right().sorted_by(|row| row.change.amount()),
        owned
            .right()
            .sorted_by(|row| f64::from(row.entry.owned_count)),
        remove_column(on_remove),
    ]
}

pub fn compact_layout(on_remove: Callback<Arc<WatchRow>>) -> DataTableCompact<WatchRow> {
    let item = Column::new("item", columns::ITEM, ITEM_NARROW_TRACK, |row| {
        let change = change_cell(row);
        view! {
            <ItemLabel
                name=row.name().to_owned()
                image_url=row.entry.item.image_url.clone()
                rarity_color=row.entry.item.rarity_color.clone()
                size=THUMB_SIZE
                compact_on_narrow=true
                name_fit=NameFit::Single
            >
                <div class=COMPACT_DETAIL_CLASS>{change}</div>
            </ItemLabel>
        }
    });
    DataTableCompact {
        columns: vec![
            item.sorted_by(|row| row.name().to_owned()),
            // The sort menu says "Price"; the header stays for screen readers only.
            price_column(PRICE_NARROW_TRACK).hide_header(),
            remove_column(on_remove),
        ],
        row_height: NARROW_ROW_HEIGHT,
        sort_options: &SORT_OPTIONS,
        sort_label: SORT_LABEL,
    }
}

fn price_column(track: Track) -> Column {
    let price = |row: &Arc<WatchRow>| match row.entry.item.price {
        Some(price) => format_money(price, &row.currency),
        None => EMPTY.to_owned(),
    };
    Column::new(PRICE_COLUMN, columns::PRICE, track, price).right()
}

fn remove_column(on_remove: Callback<Arc<WatchRow>>) -> Column {
    let button = move |row: &Arc<WatchRow>| {
        let label = remove_aria(row.name());
        let removing = row.removing.clone();
        let row = Arc::clone(row);
        view! {
            <button
                type="button"
                aria-label=label
                title=REMOVE
                disabled=move || removing.get()
                on:click=move |_| on_remove.run(Arc::clone(&row))
                class=REMOVE_BUTTON_CLASS
            >
                <Icon icon=&icons::X size=ICON_SIZE />
            </button>
        }
    };
    Column::new("remove", columns::ACTIONS, REMOVE_TRACK, button)
        .hide_header()
        .right()
}

fn change_cell(row: &WatchRow) -> impl IntoView + use<> {
    let (amount, ratio) = match &row.change {
        WatchlistChange::Known { amount, ratio } => (*amount, *ratio),
        WatchlistChange::Unknown { reason } => {
            return view! {
                <span class=UNKNOWN_CLASS title=reason.clone()>
                    <span aria-hidden="true">{EMPTY}</span>
                    <span class="sr-only">{reason.clone()}</span>
                </span>
            }
            .into_any();
        }
    };
    let (arrow, tone) = if amount >= 0.0 {
        (&icons::CHEVRON_UP, UP_CLASS)
    } else {
        (&icons::CHEVRON_DOWN, DOWN_CLASS)
    };
    let ratio = ratio.map(|ratio| {
        view! { <span class=RATIO_CLASS>{format_percent(ratio)}</span> }
    });
    view! {
        <span class=cn!(CHANGE_CLASS, tone)>
            <Icon icon=arrow size=ICON_SIZE />
            {format_signed_money(amount, &row.currency)}
            {ratio}
        </span>
    }
    .into_any()
}

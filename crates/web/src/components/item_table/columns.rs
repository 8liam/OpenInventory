//! What each column shows and sorts by.

use super::config::{
    ACCOUNT_ID, CHARMS_VALUE_CLASS, DETAIL_SEPARATOR, FLOAT_ID, HIGHLIGHTS_ID, INSPECT_CLASS,
    INSPECT_ID, ITEM_ID, LOCATION_ID, MUTED_CLASS, NARROW_ROW_HEIGHT,
    NARROW_ROW_WITH_ACCOUNT_HEIGHT, PRICE_ID, SORT_OPTIONS, TYPE_ID, tracks,
};
use crate::components::account_name::AccountName;
use crate::components::data_table::{DataTableColumn, DataTableCompact, SortValue};
use crate::components::highlight_disclosure::HighlightDisclosure;
use crate::components::item_cell::{ItemCell, PATTERN_LABEL};
use crate::components::item_inspect::{BUTTON_LABEL, ItemInspectButton};
use crate::components::item_label::NameFit;
use crate::stores::float_threshold;
use leptos::prelude::*;
use oi_core::copy::{accounts, common, item_columns, item_grid_card, items};
use oi_core::items::attached_value::attached_charms_value;
use oi_core::items::item_sort_config::ITEM_SORT_LABEL;
use oi_core::items::listed_item::ListedItem;
use oi_core::utils::format::{format_float, format_money};
use std::collections::HashMap;
use std::sync::Arc;

type Column = DataTableColumn<ListedItem>;

/// What the columns depend on besides the item. The signals are read as a cell is drawn, so a new
/// currency redraws the cells and leaves the rows and their order alone.
#[derive(Clone, Copy)]
pub struct ColumnContext {
    pub currency: Signal<String>,
    pub show_location: bool,
    pub account_names: Option<Signal<HashMap<String, String>>>,
}

impl ColumnContext {
    fn owner(self, item: &ListedItem) -> Option<String> {
        self.account_names?.read().get(&item.account_id).cloned()
    }
}

fn muted(text: &str) -> impl IntoView + use<> {
    view! { <span class=MUTED_CLASS>{text.to_owned()}</span> }
}

fn inspect(context: ColumnContext) -> Column {
    let cell = move |item: &Arc<ListedItem>| {
        view! {
            <ItemInspectButton
                item=Arc::clone(item)
                currency=context.currency.get()
                class=INSPECT_CLASS
            />
        }
    };
    Column::new(INSPECT_ID, BUTTON_LABEL, tracks::INSPECT, cell)
        .right()
        .hide_header()
}

fn price_cell(item: &ListedItem, currency: &str) -> impl IntoView + use<> {
    let price = item.price.map(|price| format_money(price, currency));
    let charms = attached_charms_value(item).map(|value| {
        view! {
            <span class=CHARMS_VALUE_CLASS title=item_grid_card::CHARMS_VALUE_TITLE>
                {item_grid_card::CHARMS_VALUE_PREFIX}
                {format_money(value, currency)}
            </span>
        }
    });
    view! {
        {price.unwrap_or_else(|| common::EMPTY.to_owned())}
        {charms}
    }
}

/// Every column, for where there is room.
pub fn wide_columns(context: ColumnContext) -> Vec<Column> {
    let ColumnContext {
        currency,
        show_location,
        account_names,
    } = context;
    let item = Column::new(
        ITEM_ID,
        item_columns::ITEM,
        tracks::ITEM,
        move |item: &Arc<ListedItem>| {
            view! {
                <ItemCell item=Arc::clone(item) name_fit=NameFit::Single currency=currency.get() />
            }
        },
    )
    .sorted_by(|item| item.name.clone());
    let account = account_names.map(|_| {
        Column::new(
            ACCOUNT_ID,
            accounts::COLUMN,
            tracks::ACCOUNT,
            move |item: &Arc<ListedItem>| {
                let owner = context.owner(item).filter(|owner| !owner.is_empty());
                owner.map(|owner| view! { <AccountName name=owner class=MUTED_CLASS /> })
            },
        )
        .sorted_by(move |item| {
            context
                .owner(item)
                .map_or(SortValue::Missing, SortValue::Text)
        })
    });
    let location = show_location.then(|| {
        Column::new(
            LOCATION_ID,
            item_columns::LOCATION,
            tracks::LOCATION,
            |item: &Arc<ListedItem>| muted(&item.location_name),
        )
        .sorted_by(|item| item.location_name.clone())
    });
    let kind = Column::new(
        TYPE_ID,
        item_columns::TYPE,
        tracks::TYPE,
        |item: &Arc<ListedItem>| muted(&item.category),
    )
    .sorted_by(|item| item.category.clone());
    let float = Column::new(
        FLOAT_ID,
        item_columns::FLOAT,
        tracks::FLOAT,
        |item: &Arc<ListedItem>| {
            let float = item.wear.map(format_float);
            float.unwrap_or_else(|| common::EMPTY.to_owned())
        },
    )
    .right()
    .sorted_by(|item| item.wear);
    // Orders rows T1 first, then other highlights, then by price; the cell's tier (or marker)
    // opens every reason.
    let highlights = Column::new(
        HIGHLIGHTS_ID,
        items::HIGHLIGHTS,
        tracks::HIGHLIGHTS,
        |item: &Arc<ListedItem>| view! { <HighlightDisclosure item=Arc::clone(item) /> },
    )
    .right()
    .sorted_by(|item| item.highlights(float_threshold()).sort_value(item.price));
    let price = Column::new(
        PRICE_ID,
        item_columns::PRICE,
        tracks::PRICE,
        move |item: &Arc<ListedItem>| price_cell(item, &currency.read()),
    )
    .right()
    .sorted_by(|item| item.price);
    [Some(item), account, location]
        .into_iter()
        .flatten()
        .chain([kind, float, highlights, price, inspect(context)])
        .collect()
}

/// The muted line of a compact row: whichever of where it is, its float and its pattern are known.
fn detail_line(item: &ListedItem, show_location: bool) -> String {
    let location = show_location.then(|| item.location_name.clone());
    let float = item.wear.map(format_float);
    let pattern = item.pattern;
    let pattern = pattern.map(|pattern| format!("{PATTERN_LABEL} #{pattern}"));
    let known = [location, float, pattern].into_iter().flatten();
    let known: Vec<String> = known.filter(|part| !part.is_empty()).collect();
    known.join(DETAIL_SEPARATOR)
}

/// Compact rows carry where the item is and its float, the owner and the highlight button under
/// the name.
pub fn compact_layout(context: ColumnContext) -> DataTableCompact<ListedItem> {
    let ColumnContext {
        currency,
        show_location,
        account_names,
    } = context;
    let item = Column::new(
        ITEM_ID,
        item_columns::ITEM,
        tracks::ITEM_NARROW,
        move |item: &Arc<ListedItem>| {
            view! {
                <ItemCell
                    item=Arc::clone(item)
                    currency=currency.get()
                    detail=detail_line(item, show_location)
                    nostrip:account=context.owner(item)
                    compact=true
                    name_fit=NameFit::Double
                />
            }
        },
    )
    .sorted_by(|item| item.name.clone());
    // The sort menu already says "Price"; the header stays for screen readers only.
    let price = Column::new(
        PRICE_ID,
        item_columns::PRICE,
        tracks::PRICE_NARROW,
        move |item: &Arc<ListedItem>| price_cell(item, &currency.read()),
    )
    .right()
    .hide_header();
    DataTableCompact {
        columns: vec![item, price, inspect(context)],
        row_height: narrow_row_height(account_names.is_some()),
        sort_options: &SORT_OPTIONS,
        sort_label: ITEM_SORT_LABEL,
    }
}

pub const fn narrow_row_height(shows_account: bool) -> f64 {
    if shows_account {
        NARROW_ROW_WITH_ACCOUNT_HEIGHT
    } else {
        NARROW_ROW_HEIGHT
    }
}

#[cfg(test)]
mod tests {
    use super::detail_line;
    use oi_core::items::listed_item::ListedItem;
    use oi_core::items::types::ItemView;

    fn listed(location: &str, wear: Option<f64>, pattern: Option<u32>) -> ListedItem {
        let mut samples: serde_json::Value =
            serde_json::from_str(include_str!("../../../tests/browser/items/samples.json"))
                .unwrap();
        let plain: ItemView = serde_json::from_value(samples["plain"].take()).unwrap();
        ListedItem::new(ItemView {
            location_name: location.to_owned(),
            wear,
            pattern,
            ..plain
        })
    }

    #[test]
    fn the_detail_line_joins_what_is_known() {
        let knife = listed("Knives", Some(0.1234), Some(7));
        assert_eq!(detail_line(&knife, true), "Knives · 0.1234 · Pattern #7");
        assert_eq!(detail_line(&knife, false), "0.1234 · Pattern #7");
    }

    #[test]
    fn what_is_missing_leaves_no_separator_behind() {
        assert_eq!(
            detail_line(&listed("Inventory", None, None), true),
            "Inventory"
        );
        assert_eq!(detail_line(&listed("", Some(0.5), None), true), "0.5000");
        assert_eq!(detail_line(&listed("", None, None), true), "");
    }
}

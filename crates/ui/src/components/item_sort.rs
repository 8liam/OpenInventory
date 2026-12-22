use super::data_table::{Sort, SortOption, SortValue};
use oi_core::items::item_sort_config::{ITEM_SORTS, ItemSort, ItemSortField, ItemSortId};
use oi_core::items::listed_item::ListedItem;
use oi_core::settings::config::FloatThresholdId;

/// What an item is sorted by, in the table and in the grid.
pub fn item_sort_value(
    item: &ListedItem,
    field: ItemSortField,
    threshold: FloatThresholdId,
) -> SortValue<'_> {
    match field {
        ItemSortField::Item => item.name.as_str().into(),
        ItemSortField::Price => item.price.into(),
        ItemSortField::Float => item.wear.into(),
        ItemSortField::Highlights => {
            SortValue::Number(item.highlights(threshold).sort_value(item.price))
        }
    }
}

/// The entry of the sort menu called `id`.
pub fn item_sort(id: ItemSortId) -> Option<&'static ItemSort> {
    ITEM_SORTS.iter().find(|sort| sort.id == id)
}

/// The sort menu's entries for a table, whose columns have the names of the fields.
pub fn sort_options() -> Vec<SortOption> {
    let option = |sort: &ItemSort| SortOption {
        id: sort.id.as_str(),
        label: sort.label,
        trigger_label: sort.trigger_label,
        sort: Sort {
            column: sort.field.as_str(),
            direction: sort.direction,
        },
    };
    ITEM_SORTS.iter().map(option).collect()
}

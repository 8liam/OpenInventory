//! The item orderings offered by the card grid's sort menu and the compact table's.

use crate::utils::string_enum;

string_enum! {
    pub enum ItemSortId {
        PriceDesc = "price-desc",
        PriceAsc = "price-asc",
        FloatAsc = "float-asc",
        FloatDesc = "float-desc",
        HighlightsDesc = "highlights-desc",
        NameAsc = "name-asc",
        NameDesc = "name-desc",
    }
}

string_enum! {
    /// The item table's column id for the same key, so both views agree on what each entry means.
    pub enum ItemSortField {
        Price = "price",
        Float = "float",
        Highlights = "highlights",
        Item = "item",
    }
}

string_enum! {
    pub enum SortDirection {
        Asc = "asc",
        Desc = "desc",
    }
}

/// One entry of the sort menu. Missing prices and floats always sort last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ItemSort {
    pub id: ItemSortId,
    pub label: &'static str,
    pub trigger_label: &'static str,
    pub field: ItemSortField,
    pub direction: SortDirection,
}

pub const ITEM_SORTS: [ItemSort; 7] = [
    ItemSort {
        id: ItemSortId::PriceDesc,
        label: "Price: high to low",
        trigger_label: "Price ↓",
        field: ItemSortField::Price,
        direction: SortDirection::Desc,
    },
    ItemSort {
        id: ItemSortId::PriceAsc,
        label: "Price: low to high",
        trigger_label: "Price ↑",
        field: ItemSortField::Price,
        direction: SortDirection::Asc,
    },
    ItemSort {
        id: ItemSortId::FloatAsc,
        label: "Float: low to high",
        trigger_label: "Float ↑",
        field: ItemSortField::Float,
        direction: SortDirection::Asc,
    },
    ItemSort {
        id: ItemSortId::FloatDesc,
        label: "Float: high to low",
        trigger_label: "Float ↓",
        field: ItemSortField::Float,
        direction: SortDirection::Desc,
    },
    ItemSort {
        id: ItemSortId::HighlightsDesc,
        label: "Highlights: best first",
        trigger_label: "Best",
        field: ItemSortField::Highlights,
        direction: SortDirection::Desc,
    },
    ItemSort {
        id: ItemSortId::NameAsc,
        label: "Name: A to Z",
        trigger_label: "A–Z",
        field: ItemSortField::Item,
        direction: SortDirection::Asc,
    },
    ItemSort {
        id: ItemSortId::NameDesc,
        label: "Name: Z to A",
        trigger_label: "Z–A",
        field: ItemSortField::Item,
        direction: SortDirection::Desc,
    },
];

pub const DEFAULT_ITEM_SORT: ItemSortId = ItemSortId::PriceDesc;
pub const ITEM_SORT_LABEL: &str = "Sort items";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_validated_sort_ids_match_the_sort_menu() {
        let menu: Vec<ItemSortId> = ITEM_SORTS.iter().map(|sort| sort.id).collect();
        assert_eq!(menu, ItemSortId::ALL);
    }
}

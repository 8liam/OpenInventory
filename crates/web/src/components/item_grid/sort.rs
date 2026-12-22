use crate::components::data_table::{
    Ranks, SortDirection, SortKey, SortValue, cached_sort, sort_rows,
};
use crate::signals::row_memo;
use crate::stores::float_threshold;
use leptos::prelude::*;
use oi_core::items::item_sort_config::ItemSortId;
use oi_core::items::listed_item::ListedItem;
use std::sync::Arc;

type Items = Vec<Arc<ListedItem>>;

fn sort_items(items: &[Arc<ListedItem>], sort: ItemSortId) -> Items {
    let price: SortKey<ListedItem> = Arc::new(|item| item.price.into());
    let float: SortKey<ListedItem> = Arc::new(|item| item.wear.into());
    let name: SortKey<ListedItem> = Arc::new(|item| item.name.clone().into());
    match sort {
        ItemSortId::PriceDesc => sort_rows(items, &price, SortDirection::Desc),
        ItemSortId::PriceAsc => sort_rows(items, &price, SortDirection::Asc),
        ItemSortId::FloatAsc => sort_rows(items, &float, SortDirection::Asc),
        ItemSortId::FloatDesc => sort_rows(items, &float, SortDirection::Desc),
        ItemSortId::NameAsc => sort_rows(items, &name, SortDirection::Asc),
        ItemSortId::NameDesc => sort_rows(items, &name, SortDirection::Desc),
        ItemSortId::HighlightsDesc => {
            // T1 first, and within a rank the price: the second sort keeps the order of the first.
            let rank: SortKey<ListedItem> = Arc::new(|item| {
                let rank = item.highlights(float_threshold()).rank();
                SortValue::Number(rank.into())
            });
            let by_price = sort_rows(items, &price, SortDirection::Desc);
            sort_rows(&by_price, &rank, SortDirection::Asc)
        }
    }
}

/// The items in the order of `sort`. The places of the last full sort are kept, so a search that
/// narrows the list never sorts again.
pub fn use_sorted_items(items: Signal<Items>, sort: Signal<ItemSortId>) -> Memo<Items> {
    let kept = StoredValue::new(None::<(ItemSortId, Ranks<usize>)>);
    row_memo(move |_| {
        let sort = sort.get();
        let ranks = kept.try_update_value(Option::take).flatten();
        let mut ranks = ranks
            .filter(|(kept_for, _)| *kept_for == sort)
            .map_or_else(Ranks::new, |(_, ranks)| ranks);
        let sorted = cached_sort(
            &items.read(),
            &mut ranks,
            |item| Arc::as_ptr(item).addr(),
            |items| sort_items(items, sort),
        );
        kept.set_value(Some((sort, ranks)));
        sorted
    })
}

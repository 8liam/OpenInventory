use super::units::Units;
use crate::components::item_collection::ItemCollection;
use crate::components::item_table::{ItemSelection, ItemTableSkeleton};
use crate::components::loading_region::LoadingRegion;
use crate::components::skeleton::Skeleton;
use crate::components::transfer_bar::TransferBar;
use crate::components::view_toggle::ViewToggle;
use crate::signals::row_memo;
use crate::stores::VIEW_MODE;
use leptos::prelude::*;
use oi_core::copy::storage as copy;
use oi_core::storage::page_config::{CONTENTS_CLASS, classes};
use oi_core::storage::types::StorageUnit;
use oi_core::utils::format::format_money;
use oi_core::utils::js_number::sum;
use oi_core::utils::plural::format_count;
use oi_core::utils::plural_types::PluralForms;
use std::collections::HashSet;

const ITEMS: PluralForms = PluralForms {
    one: copy::items::ONE,
    other: copy::items::OTHER,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Body {
    Items,
    Loading,
    Empty,
    Unselected,
}

/// What is in the selected unit, and the bar that moves picked items out of it.
#[component]
pub fn UnitContents(
    units: Units,
    selected: Memo<Option<StorageUnit>>,
    picked: RwSignal<HashSet<String>>,
    currency: Signal<String>,
    #[prop(into)] account_name: MaybeProp<String>,
    busy: Memo<bool>,
) -> impl IntoView {
    let unit_id = Memo::new(move |_| selected.read().as_ref().map(|unit| unit.id.clone()));
    let items = row_memo(move |_| {
        let unit_id = unit_id.read();
        unit_id
            .as_deref()
            .map_or_else(Vec::new, |id| units.items_in(id))
    });
    let picked_items = row_memo(move |_| {
        let picked = picked.read();
        if picked.is_empty() {
            return Vec::new();
        }
        let items = items.read();
        let items = items.iter().filter(|item| picked.contains(item.row_key()));
        items.cloned().collect()
    });
    let any_picked = Memo::new(move |_| !picked_items.read().is_empty());
    let pending = Memo::new(move |_| {
        let selected = selected.read();
        selected.as_ref().is_some_and(|unit| units.is_pending(unit))
    });
    let has_unit = Memo::new(move |_| selected.read().is_some());
    let clear = move || picked.set(HashSet::new());
    let selection = ItemSelection {
        selected: picked.into(),
        on_change: Callback::new(move |next| picked.set(next)),
    };

    let value = move || {
        if pending.get() {
            return view! { <Skeleton class=classes::VALUE_SKELETON /> }.into_any();
        }
        let value = move || {
            let items = items.read();
            let value = sum(items.iter().filter_map(|item| item.price));
            format_money(value, &currency.read())
        };
        view! { <span class=classes::VALUE>{value}</span> }.into_any()
    };
    let name = move || {
        let selected = selected.read();
        selected.as_ref().map(|unit| unit.name.clone())
    };
    let count = move || {
        let selected = selected.read();
        let count = selected.as_ref().map_or(0, |unit| unit.item_count);
        format_count(count as usize, ITEMS)
    };
    let header = move || {
        has_unit.get().then(|| {
            view! {
                <div class=classes::CONTENTS_HEADER>
                    <p class=classes::MUTED>
                        <span class=classes::UNIT_NAME>{name}</span>
                        " · "
                        {count}
                        " · "
                        {copy::VALUE}
                        " "
                        {value}
                    </p>
                    <ViewToggle
                        value=Signal::derive(|| VIEW_MODE.get())
                        on_change=|mode| VIEW_MODE.set(mode)
                    />
                </div>
            }
        })
    };
    let bar = move || {
        any_picked.get().then(|| {
            view! {
                <TransferBar
                    selected=picked_items
                    units=units.all
                    account_name=account_name
                    busy=busy
                    on_clear=move |()| clear()
                />
            }
        })
    };
    let body = Memo::new(move |_| {
        if !items.read().is_empty() {
            Body::Items
        } else if pending.get() {
            Body::Loading
        } else if selected.read().as_ref().is_some_and(|unit| unit.loaded) {
            Body::Empty
        } else {
            Body::Unselected
        }
    });
    let body = move || match body.get() {
        Body::Items => view! {
            <ItemCollection
                view=Signal::derive(|| VIEW_MODE.get())
                items=items
                currency=currency
                show_location=false
                scroll_key=unit_id
                selection=selection
            />
        }
        .into_any(),
        Body::Loading => view! {
            <LoadingRegion class=classes::SKELETON_REGION>
                <ItemTableSkeleton show_location=false selectable=true />
            </LoadingRegion>
        }
        .into_any(),
        Body::Empty => view! { <p class=classes::MUTED>{copy::UNIT_EMPTY}</p> }.into_any(),
        Body::Unselected => view! { <p class=classes::MUTED>{copy::SELECT_UNIT}</p> }.into_any(),
    };
    view! { <div class=CONTENTS_CLASS>{header} {bar} {body}</div> }
}

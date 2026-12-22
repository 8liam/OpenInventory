use super::config::{
    CAPACITY, CAPACITY_CLASS, COUNT_CLASS, FOOTER_CLASS, FULL, FULL_CLASS, FULL_TEXT_CLASS,
    HEADER_CLASS, HIT_CLASS, ICON_SIZE, NAME_CLASS, NEARLY_FULL, PREVIEW_COUNT, ROOT_CLASS,
    SELECTED_CLASS, THUMB_SIZE, THUMB_SKELETON_CLASS, THUMBS_CLASS, VALUE_CLASS,
    VALUE_SKELETON_CLASS, WARN_CLASS, WARN_FROM, WIDTH_CLASS, capacity,
};
use super::crate_dots::CrateDots;
use crate::components::item_thumb::ItemThumb;
use crate::components::skeleton::Skeleton;
use crate::components::unit_name::UnitName;
use crate::dom::aria;
use crate::icons::{self, Icon};
use crate::signals::AsyncCallback;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::copy::{common, storage};
use oi_core::items::listed_item::ListedItem;
use oi_core::storage::types::StorageUnit;
use oi_core::utils::format::{format_integer, format_money};
use oi_core::utils::js_number::sum;
use oi_core::utils::plural::format_count;
use oi_core::utils::plural_types::PluralForms;
use std::sync::Arc;

const ITEMS: PluralForms = PluralForms {
    one: storage::items::ONE,
    other: storage::items::OTHER,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Room {
    Plenty,
    NearlyFull,
    Full,
}

/// Image and rarity colour of the most expensive items that have a picture.
fn preview(items: &[Arc<ListedItem>]) -> Vec<(String, Option<String>)> {
    let price = |item: &ListedItem| item.price.unwrap_or(0.0);
    let mut pictured: Vec<_> = items
        .iter()
        .filter_map(|item| {
            let image = item.image_url.as_ref().filter(|url| !url.is_empty())?;
            Some((image, item))
        })
        .collect();
    pictured.sort_by(|(_, a), (_, b)| price(b).total_cmp(&price(a)));
    let shown = pictured.into_iter().take(PREVIEW_COUNT);
    shown
        .map(|(image, item)| (image.clone(), item.rarity_color.clone()))
        .collect()
}

/// A storage unit: its name, value, how full it is and its best items. Pressing it selects it.
#[component]
pub fn UnitCard(
    #[prop(into)] unit: Signal<StorageUnit>,
    #[prop(into)] items: Signal<Vec<Arc<ListedItem>>>,
    #[prop(into)] currency: Signal<String>,
    #[prop(into)] selected: Signal<bool>,
    /// Value and preview are still being worked out; show placeholders, not a misleading $0.
    #[prop(optional, into)]
    loading: Signal<bool>,
    #[prop(into)] on_select: Callback<()>,
    #[prop(into)] on_rename: AsyncCallback<String>,
) -> impl IntoView {
    let name = Memo::new(move |_| unit.read().name.clone());
    let count = Memo::new(move |_| unit.read().item_count);
    let loading = Memo::new(move |_| loading.get());
    let value = Memo::new(move |_| {
        let items = items.read();
        sum(items.iter().filter_map(|item| item.price))
    });
    let preview = Memo::new(move |_| preview(&items.read()));
    let room = Memo::new(move |_| match count.get() {
        CAPACITY.. => Room::Full,
        WARN_FROM.. => Room::NearlyFull,
        _ => Room::Plenty,
    });
    let value = move || {
        if loading.get() {
            return view! { <Skeleton class=VALUE_SKELETON_CLASS /> }.into_any();
        }
        let value = move || {
            if unit.read().loaded {
                format_money(value.get(), &currency.read())
            } else {
                common::EMPTY.to_owned()
            }
        };
        view! { <p class=VALUE_CLASS>{value}</p> }.into_any()
    };
    let capacity_class = move || {
        let state = match room.get() {
            Room::Plenty => None,
            Room::NearlyFull => Some(WARN_CLASS),
            Room::Full => Some(FULL_CLASS),
        };
        cn!(CAPACITY_CLASS, state)
    };
    let room_icon = move || match room.get() {
        Room::Plenty => None,
        Room::NearlyFull => Some(&icons::ALERT_TRIANGLE),
        Room::Full => Some(&icons::CIRCLE_X),
    };
    let room_icon = move || room_icon().map(|icon| view! { <Icon icon=icon size=ICON_SIZE /> });
    let room_text = move || match room.get() {
        Room::Plenty => None,
        Room::NearlyFull => Some(view! { <span class="sr-only">{NEARLY_FULL}</span> }),
        Room::Full => Some(view! { <span class=FULL_TEXT_CLASS>{FULL}</span> }),
    };
    let used = move || {
        capacity(
            &format_integer(count.get().into()),
            &format_integer(CAPACITY.into()),
        )
    };
    let placeholders = Memo::new(move |_| PREVIEW_COUNT.min(count.get() as usize));
    let thumbs = move || {
        if loading.get() {
            let slots = placeholders.get();
            let slot = |_| {
                let size = format!("width: {THUMB_SIZE}px; height: {THUMB_SIZE}px");
                view! { <Skeleton class=THUMB_SKELETON_CLASS style=size /> }
            };
            let slots = (slots > 0).then(|| (0..slots).map(slot).collect_view())?;
            return Some(view! { <span class=THUMBS_CLASS>{slots}</span> }.into_any());
        }
        let thumb = |(image, color): (String, Option<String>)| {
            view! { <ItemThumb image_url=image rarity_color=color size=THUMB_SIZE /> }
        };
        let preview = preview.get();
        let thumbs =
            (!preview.is_empty()).then(|| preview.into_iter().map(thumb).collect_view())?;
        Some(view! { <span class=THUMBS_CLASS>{thumbs}</span> }.into_any())
    };
    view! {
        <div class=move || {
            cn!(ROOT_CLASS, WIDTH_CLASS, selected.get().then_some(SELECTED_CLASS))
        }>
            // The select target covers the card; the rename control sits above it.
            <button
                type="button"
                on:click=move |_| on_select.run(())
                aria-pressed=move || aria(selected.get())
                aria-label=name
                class=HIT_CLASS
            ></button>
            <div class=HEADER_CLASS>
                <div class=NAME_CLASS>
                    <UnitName name=name on_rename=on_rename />
                    <p class=COUNT_CLASS>{move || format_count(count.get() as usize, ITEMS)}</p>
                </div>
                {value}
            </div>
            <CrateDots count=count />
            <div class=FOOTER_CLASS>
                <span class=capacity_class>{room_icon} {used} {room_text}</span>
                {thumbs}
            </div>
        </div>
    }
}

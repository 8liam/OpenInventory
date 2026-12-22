use super::config::{COUNT_CLASS, LIST_CLASS, ROW_CLASS, THUMB_SIZE};
use crate::components::item_label::ItemLabel;
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::cases::types::PulledItem;
use oi_core::copy::cases::TIMES_SUFFIX;
use oi_core::utils::format::format_integer;

fn rarity_color(item: &PulledItem) -> Option<String> {
    let color = item.color.as_ref().filter(|color| !color.is_empty());
    color.map(|color| format!("#{color}"))
}

/// Items (or cases) ranked by how often they show up.
#[component]
pub fn PulledList(#[prop(into)] items: Signal<Vec<PulledItem>>) -> impl IntoView {
    let row = |item: Signal<PulledItem>| {
        view! {
            <li class=ROW_CLASS>
                <ItemLabel
                    name=Signal::derive(move || item.read().name.clone())
                    image_url=Signal::derive(move || item.read().image_url.clone())
                    rarity_color=Signal::derive(move || rarity_color(&item.read()))
                    size=THUMB_SIZE
                />
                <span class=COUNT_CLASS>
                    {TIMES_SUFFIX}
                    {move || format_integer(item.read().count.into())}
                </span>
            </li>
        }
    };
    view! { <ul class=LIST_CLASS>{keyed(items, |_, item| item.name.clone(), row)}</ul> }
}

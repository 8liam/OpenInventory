use super::config::{
    CASE_CLASS, EMPTY_CLASS, GOLD_COLOR, LIST_CLASS, ORIGIN_CLASS, ROW_CLASS, THUMB_SIZE,
};
use crate::components::item_label::ItemLabel;
use crate::dom::local_date;
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::cases::types::CaseOpening;

fn rarity_color(opening: &CaseOpening) -> Option<String> {
    if opening.is_gold {
        return Some(GOLD_COLOR.to_owned());
    }
    let color = opening.color.as_ref().filter(|color| !color.is_empty());
    color.map(|color| format!("#{color}"))
}

fn case_name(opening: &CaseOpening) -> Option<String> {
    opening.case_name.clone().filter(|name| !name.is_empty())
}

/// Pulled items with the case they came from and when.
#[component]
pub fn OpeningList(
    #[prop(into)] openings: Signal<Vec<CaseOpening>>,
    #[prop(into)] empty_text: Signal<String>,
) -> impl IntoView {
    let empty = Memo::new(move |_| openings.read().is_empty());
    let row = |opening: Signal<CaseOpening>| {
        let case = move || {
            case_name(&opening.read()).map(|name| view! { <span class=CASE_CLASS>{name}</span> })
        };
        view! {
            <li class=ROW_CLASS>
                <ItemLabel
                    name=Signal::derive(move || opening.read().item_name.clone())
                    image_url=Signal::derive(move || opening.read().image_url.clone())
                    rarity_color=Signal::derive(move || rarity_color(&opening.read()))
                    size=THUMB_SIZE
                />
                <span class=ORIGIN_CLASS>
                    {case}
                    {move || local_date(opening.read().opened_at)}
                </span>
            </li>
        }
    };
    move || {
        if empty.get() {
            view! { <p class=EMPTY_CLASS>{empty_text}</p> }.into_any()
        } else {
            // By place: two pulls of one item can share a second, and rows hold nothing to keep.
            let rows = keyed(openings, |index, _| index, row);
            view! { <ul class=LIST_CLASS>{rows}</ul> }.into_any()
        }
    }
}

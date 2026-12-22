use super::config::{ICON_SIZE, PRICE_CLASS, ROW_CLASS, THUMB_SIZE};
use crate::components::button::Button;
use crate::components::item_label::ItemLabel;
use crate::dom::aria;
use crate::icons::{self, Icon};
use leptos::prelude::*;
use oi_core::copy::watchlist as copy;
use oi_core::utils::format::format_money;
use oi_core::watchlist::types::WatchlistCatalogItem;

/// Whether a found item is on the watchlist.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Watching {
    No,
    Adding,
    Yes,
}

/// One item the search found, and the button that adds it.
#[component]
pub fn SearchResult(
    result: Signal<WatchlistCatalogItem>,
    /// What the prices are in.
    currency: Signal<String>,
    watching: Signal<Watching>,
    on_add: Callback<String>,
) -> impl IntoView {
    let name = Signal::derive(move || result.read().market_hash_name.clone());
    let price = move || match result.read().price {
        Some(price) => format_money(price, &currency.read()),
        None => copy::NO_PRICE.to_owned(),
    };
    let label = move || match watching.get() {
        Watching::Yes => copy::added_aria(&name.read()),
        Watching::No | Watching::Adding => copy::add_aria(&name.read()),
    };
    let icon = Signal::derive(move || match watching.get() {
        Watching::Yes => &icons::CHECK,
        Watching::No | Watching::Adding => &icons::PLUS,
    });
    let text = move || match watching.get() {
        Watching::Yes => copy::ADDED,
        Watching::Adding => copy::ADDING,
        Watching::No => copy::ADD,
    };
    let add = move |_| {
        if watching.get_untracked() == Watching::No {
            on_add.run(name.get_untracked());
        }
    };
    view! {
        <li class=ROW_CLASS>
            <div class="min-w-0 flex-1">
                <ItemLabel
                    name=name
                    image_url=Signal::derive(move || result.read().image_url.clone())
                    rarity_color=Signal::derive(move || result.read().rarity_color.clone())
                    size=THUMB_SIZE
                />
            </div>
            <span class=PRICE_CLASS>{price}</span>
            // One button for every state, so focus stays put when it flips to "Added".
            <Button
                small=true
                attr:aria-label=label
                attr:aria-disabled=move || aria(watching.get() != Watching::No)
                on:click=add
            >
                <Icon icon=icon size=ICON_SIZE />
                {text}
            </Button>
        </li>
    }
}

use super::config::{
    GAIN_CLASS, ICON_SIZE, ICON_STROKE, LOSS_CLASS, PERCENT_SCALE, RARITY_CLASS, TILE_CLASS,
    quantity,
};
use crate::components::item_thumb::ItemThumb;
use crate::dom::percent;
use crate::icons::{self, Icon};
use leptos::prelude::*;
use oi_core::copy::common::EMPTY;
use oi_core::utils::format::{format_chance, format_money, format_signed_money};

/// An input or a possible outcome of a contract, as a card.
#[component]
pub fn TradeUpItemTile(
    #[prop(into)] name: String,
    image_url: Option<String>,
    rarity_color: Option<String>,
    price: Option<f64>,
    #[prop(into)] currency: String,
    /// How many of it go into the contract.
    #[prop(optional)]
    count: Option<u32>,
    /// The chance of getting it.
    #[prop(optional)]
    probability: Option<f64>,
    /// What the contract costs; with it the tile says what getting this item would earn or lose.
    #[prop(optional)]
    input_cost: Option<f64>,
) -> impl IntoView {
    let rarity = rarity_color
        .as_deref()
        .filter(|color| !color.is_empty())
        .map(|color| {
            let style = format!("background: {color}");
            view! { <span aria-hidden="true" class=RARITY_CLASS style=style></span> }
        });
    let price_text = match price {
        Some(price) => format_money(price, &currency),
        None => EMPTY.to_owned(),
    };
    let count =
        count.map(|count| view! { <span class="text-muted-foreground">{quantity(count)}</span> });
    let chance = probability.map(|probability| {
        view! { <p class="tabular text-muted-foreground">{format_chance(probability)}</p> }
    });
    let profit = price.zip(input_cost).map(|(price, cost)| price - cost);
    let profit = profit.map(|profit| {
        let (icon, class) = if profit >= 0.0 {
            (&icons::CHEVRON_UP, GAIN_CLASS)
        } else {
            (&icons::CHEVRON_DOWN, LOSS_CLASS)
        };
        view! {
            <p class=class>
                <Icon icon=icon size=ICON_SIZE stroke_width=ICON_STROKE />
                {format_signed_money(profit, &currency)}
            </p>
        }
    });
    let bar = probability.map(|probability| {
        let width = format!("width: {}", percent(probability * PERCENT_SCALE));
        view! {
            <div class="h-1 bg-muted">
                <div class="h-full bg-fill-3" style=width></div>
            </div>
        }
    });
    let title = name.clone();
    view! {
        <li class=TILE_CLASS>
            <ItemThumb
                image_url=image_url
                rarity_color=rarity_color
                show_rarity_bar=false
                class="h-20 w-full rounded-none"
            />
            {rarity}
            <div class="space-y-1 border-t p-2 text-xs">
                <p class="truncate font-medium" title=title>
                    {name}
                </p>
                <div class="flex flex-wrap justify-between gap-1 font-mono tabular-nums">
                    <span>{price_text}</span>
                    {count}
                </div>
                {chance}
                {profit}
            </div>
            {bar}
        </li>
    }
}

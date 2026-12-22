use super::config::{
    CARD_CLASS, CENTS_PER_UNIT, EDGE_CLASS, FACT_LABEL_CLASS, FACT_VALUE_CLASS, FACTS_CLASS,
    GAIN_CLASS, ICON_SIZE, ICON_STROKE, IMAGE_SIZE, LOSS_CLASS, META_CLASS, META_SEPARATOR,
    PRICE_CURRENCY, RARITY_CLASS, SKIN_CLASS, WEAPON_CLASS,
};
use crate::components::item_thumb::ItemThumb;
use crate::icons::{self, Icon};
use leptos::prelude::*;
use oi_core::cn;
use oi_core::copy::common::EMPTY;
use oi_core::copy::terminal::{MARKET_VALUE, TERMINAL_PRICE, VALUE_EDGE};
use oi_core::items::types::TerminalOffer;
use oi_core::utils::format::{format_float, format_money, format_signed_money};

/// The offer on the table: the item, what the Terminal charges and what it is worth.
#[component]
pub fn OfferCard(offer: TerminalOffer, currency: String) -> impl IntoView {
    let (weapon, skin) = weapon_and_skin(&offer.name);
    let weapon =
        (!weapon.is_empty()).then(|| view! { <p class=WEAPON_CLASS>{weapon.to_owned()}</p> });
    let rarity = offer
        .rarity_color
        .as_ref()
        .filter(|color| !color.is_empty())
        .map(|color| {
            let style = format!("background: {color}");
            view! { <span aria-hidden="true" class=RARITY_CLASS style=style></span> }
        });
    // The Terminal charges in USD; the market value is in the display currency.
    let charge = offer
        .purchase_cost
        .map(|cents| f64::from(cents) / CENTS_PER_UNIT);
    let edge = match (offer.price, charge) {
        (Some(price), Some(charge)) if currency == PRICE_CURRENCY => Some(price - charge),
        _ => None,
    };
    let money = |amount: Option<f64>, currency: &str| {
        amount.map_or_else(|| EMPTY.to_owned(), |amount| format_money(amount, currency))
    };
    view! {
        <div class=CARD_CLASS>
            {rarity}
            <div class="flex min-w-0 items-center gap-4">
                <ItemThumb image_url=offer.image_url.clone() size=IMAGE_SIZE />
                <div class="min-w-0">
                    {weapon}
                    <p class=SKIN_CLASS>{skin.to_owned()}</p>
                    <p class=META_CLASS>{meta(&offer)}</p>
                </div>
            </div>
            <dl class=FACTS_CLASS>
                <dt class=FACT_LABEL_CLASS>{TERMINAL_PRICE}</dt>
                <dd class=FACT_VALUE_CLASS>{money(charge, PRICE_CURRENCY)}</dd>
                <dt class=FACT_LABEL_CLASS>{MARKET_VALUE}</dt>
                <dd class=FACT_VALUE_CLASS>{money(offer.price, &currency)}</dd>
                {edge.map(|edge| value_edge(edge, &currency))}
            </dl>
        </div>
    }
}

fn value_edge(edge: f64, currency: &str) -> impl IntoView + use<> {
    let (arrow, tone) = if edge >= 0.0 {
        (&icons::CHEVRON_UP, GAIN_CLASS)
    } else {
        (&icons::CHEVRON_DOWN, LOSS_CLASS)
    };
    view! {
        <dt class=FACT_LABEL_CLASS>{VALUE_EDGE}</dt>
        <dd class=cn!(FACT_VALUE_CLASS, EDGE_CLASS, tone)>
            <Icon icon=arrow size=ICON_SIZE stroke_width=ICON_STROKE />
            {format_signed_money(edge, currency)}
        </dd>
    }
}

/// "AK-47 | Redline" as weapon and skin; a name without a skin has an empty weapon. Text after a
/// second separator is left out, as in the TypeScript.
fn weapon_and_skin(name: &str) -> (&str, &str) {
    const SEPARATOR: &str = " | ";
    let mut parts = name.split(SEPARATOR);
    match (parts.next(), parts.next()) {
        (Some(weapon), Some(skin)) => (weapon, skin),
        _ => ("", name),
    }
}

/// Rarity, exterior and float: those the offer has.
fn meta(offer: &TerminalOffer) -> String {
    let parts = [
        offer.rarity_name.clone(),
        offer.wear_name.clone(),
        offer.wear.map(format_float),
    ];
    let known: Vec<String> = parts
        .into_iter()
        .flatten()
        .filter(|part| !part.is_empty())
        .collect();
    known.join(META_SEPARATOR)
}

use super::config::{
    FACT_CLASS, FACT_LABEL_CLASS, FACT_VALUE_CLASS, FACTS_CLASS, PRICE_CLASS, label,
};
use crate::dom::local_date_time;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::items::attached_value::{applied_stickers_value, attached_charms_value};
use oi_core::items::types::ItemView;
use oi_core::utils::format::format_money;

/// The details list: what is known of the item, one label and value per row.
pub fn fact_list(item: &ItemView, currency: Option<&str>, now: i64) -> impl IntoView + use<> {
    let money = |amount: Option<f64>| Some(format_money(amount?, currency?));
    let collections = item.collections.join(label::LIST_SEPARATOR);
    let lock = item.tradable_after.filter(|until| *until > now);
    let facts = [
        (label::PRICE, money(item.price)),
        (label::STICKERS_VALUE, money(applied_stickers_value(item))),
        (label::CHARMS_VALUE, money(attached_charms_value(item))),
        (
            label::COLLECTIONS,
            (!item.collections.is_empty()).then_some(collections),
        ),
        (label::LOCATION, Some(item.location_name.clone())),
        (label::TRADE_LOCK, lock.map(local_date_time)),
        (label::NOTE, item.note.clone()),
    ];
    let row = |(name, value): (&'static str, Option<String>)| {
        value.map(|value| {
            let price = (name == label::PRICE).then_some(PRICE_CLASS);
            view! {
                <div class=FACT_CLASS>
                    <dt class=FACT_LABEL_CLASS>{name}</dt>
                    <dd class=cn!(FACT_VALUE_CLASS, price)>{value}</dd>
                </div>
            }
        })
    };
    view! { <dl class=FACTS_CLASS>{facts.map(row)}</dl> }
}

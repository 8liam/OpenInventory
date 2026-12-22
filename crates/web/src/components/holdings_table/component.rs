use super::config::{
    FIGURES_CLASS, FIND_ITEM, HEAD_CLASS, HEADER_CLASS, LIST_CLASS, LIST_ITEM_CLASS,
    LIST_LINK_CLASS, NUMBER_CLASS, NUMBER_HEADER_CLASS, TABLE_CLASS, TABLE_LINK_CLASS, THUMB_SIZE,
    TOTAL_CLASS,
};
use crate::components::item_label::{ItemLabel, NameFit};
use crate::router::{Link, QUERY_KEY, Route, Search};
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::copy::dashboard::holdings_columns as columns;
use oi_core::items::dashboard_types::Holding;
use oi_core::utils::format::{format_integer, format_money};

/// The column names, shared with the skeleton.
#[component]
pub(super) fn TableHead() -> impl IntoView {
    view! {
        <thead class=HEAD_CLASS>
            <tr>
                <th class=HEADER_CLASS>{columns::ITEM}</th>
                <th class=NUMBER_HEADER_CLASS>{columns::QTY}</th>
                <th class=NUMBER_HEADER_CLASS>{columns::UNIT}</th>
                <th class=NUMBER_HEADER_CLASS>{columns::TOTAL}</th>
            </tr>
        </thead>
    }
}

/// The holding's item, linked to a search for it on the Items page.
#[component]
fn HoldingLink(
    holding: Signal<Holding>,
    class: &'static str,
    #[prop(optional)] name_fit: NameFit,
) -> impl IntoView {
    let search = Signal::derive(move || Search::default().with(QUERY_KEY, &holding.read().name));
    view! {
        <Link to=Route::Items search=search attr:title=FIND_ITEM class=class>
            <ItemLabel
                name=Signal::derive(move || holding.read().name.clone())
                image_url=Signal::derive(move || holding.read().image_url.clone())
                rarity_color=Signal::derive(move || holding.read().rarity_color.clone())
                size=THUMB_SIZE
                name_fit=name_fit
            />
        </Link>
    }
}

#[component]
pub fn HoldingsTable(
    #[prop(into)] holdings: Signal<Vec<Holding>>,
    #[prop(into)] currency: Signal<String>,
) -> impl IntoView {
    let count = |holding: Signal<Holding>| format_integer(f64::from(holding.read().count));
    let unit =
        move |holding: Signal<Holding>| format_money(holding.read().unit_price, &currency.read());
    let total =
        move |holding: Signal<Holding>| format_money(holding.read().total_value, &currency.read());
    let list_item = move |holding: Signal<Holding>| {
        view! {
            <li class=LIST_ITEM_CLASS>
                <HoldingLink holding=holding class=LIST_LINK_CLASS name_fit=NameFit::Wrap />
                <dl class=FIGURES_CLASS>
                    <div class="flex gap-1">
                        <dt class="text-muted-foreground">{columns::QTY}</dt>
                        <dd class="tabular">{move || count(holding)}</dd>
                    </div>
                    <div class="flex gap-1">
                        <dt class="text-muted-foreground">{columns::UNIT}</dt>
                        <dd class="tabular">{move || unit(holding)}</dd>
                    </div>
                    <div class="flex w-full justify-end gap-1 text-sm">
                        <dt class="text-muted-foreground">{columns::TOTAL}</dt>
                        <dd class="tabular font-medium">{move || total(holding)}</dd>
                    </div>
                </dl>
            </li>
        }
    };
    let row = move |holding: Signal<Holding>| {
        view! {
            <tr class="border-t">
                <td class="py-2">
                    <HoldingLink holding=holding class=TABLE_LINK_CLASS />
                </td>
                <td class=NUMBER_CLASS>{move || count(holding)}</td>
                <td class=NUMBER_CLASS>{move || unit(holding)}</td>
                <td class=TOTAL_CLASS>{move || total(holding)}</td>
            </tr>
        }
    };
    let name = |_, holding: &Holding| holding.name.clone();
    view! {
        <ul class=LIST_CLASS>{keyed(holdings, name, list_item)}</ul>
        <table class=TABLE_CLASS>
            <TableHead />
            <tbody>{keyed(holdings, name, row)}</tbody>
        </table>
    }
}

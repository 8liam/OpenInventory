use super::config::{
    ACTIVE_HEAD_CLASS, ACTIVE_ITEM_CLASS, ACTIVE_LIST_CLASS, EXPIRY_CLASS, IMAGE_SIZE,
    IN_STORAGE_CLASS, ROOT_CLASS, SEALED_ITEM_CLASS, SEALED_LIST_CLASS, TICK,
};
use super::expiry::expiry_text;
use crate::components::item_label::ItemLabel;
use crate::components::offer_panel::OfferPanel;
use crate::components::panel::Panel;
use crate::components::terminal_activate::{ActivateTrigger, TerminalActivate};
use crate::dom::{Guard, interval, local_date_time, now_ms};
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::copy::terminal as copy;
use oi_core::items::types::{INVENTORY_LOCATION_ID, ItemView};

/// Active Terminals (with their offers) first, then sealed ones that can be activated.
#[component]
pub fn TerminalList(#[prop(into)] terminals: Signal<Vec<ItemView>>) -> impl IntoView {
    let now = RwSignal::new(now_ms());
    interval(TICK, move || now.set(now_ms())).until_cleanup();
    let terminals_that_are = move |active: bool| {
        Memo::new(move |_| {
            let terminals = terminals.read();
            let of_kind = terminals.iter().filter(|item| {
                item.terminal
                    .is_some_and(|terminal| terminal.is_active == active)
            });
            of_kind.cloned().collect::<Vec<_>>()
        })
    };
    let active = terminals_that_are(true);
    let sealed = terminals_that_are(false);
    // Rows stay mounted while the list changes: an open confirmation or offer lives in its row.
    let any_active = Memo::new(move |_| !active.read().is_empty());
    let any_sealed = Memo::new(move |_| !sealed.read().is_empty());
    let active_panel = move || {
        any_active.get().then(|| {
            let row = move |item| view! { <ActiveTerminal item=item now=now /> };
            view! {
                <Panel title=copy::ACTIVE_HEADING>
                    <div class=ACTIVE_LIST_CLASS>
                        {keyed(active.into(), |_, item| item.id.clone(), row)}
                    </div>
                </Panel>
            }
        })
    };
    let sealed_panel = move || {
        any_sealed.get().then(|| {
            let row = |item| view! { <SealedTerminal item=item /> };
            view! {
                <Panel title=copy::SEALED_HEADING>
                    <div class=SEALED_LIST_CLASS>
                        {keyed(sealed.into(), |_, item| item.id.clone(), row)}
                    </div>
                </Panel>
            }
        })
    };
    view! { <div class=ROOT_CLASS>{active_panel} {sealed_panel}</div> }
}

/// Offers and activation need the Terminal in the inventory itself.
fn is_in_inventory(item: Signal<ItemView>) -> Memo<bool> {
    Memo::new(move |_| item.read().location_id == INVENTORY_LOCATION_ID)
}

#[component]
fn ActiveTerminal(item: Signal<ItemView>, #[prop(into)] now: Signal<i64>) -> impl IntoView {
    let in_inventory = is_in_inventory(item);
    let expiry = move || {
        let expires_at = item.read().terminal?.expires_at?;
        Some(view! {
            <span class=EXPIRY_CLASS>
                <span aria-hidden="true" class="live-dot"></span>
                {expiry_text(expires_at, now.get(), local_date_time)}
            </span>
        })
    };
    let offers = move || {
        in_inventory.get().then(|| {
            view! {
                <OfferPanel
                    terminal_id=Signal::derive(move || item.read().id.clone())
                    account_id=Signal::derive(move || item.read().account_id.clone())
                />
            }
        })
    };
    view! {
        <div class=ACTIVE_ITEM_CLASS>
            <div class=ACTIVE_HEAD_CLASS>
                <TerminalLabel item=item />
                {expiry}
            </div>
            {offers}
        </div>
    }
}

#[component]
fn SealedTerminal(item: Signal<ItemView>) -> impl IntoView {
    let in_inventory = is_in_inventory(item);
    let action = move || {
        if in_inventory.get() {
            view! {
                <TerminalActivate
                    item_id=Signal::derive(move || item.read().id.clone())
                    account_id=Signal::derive(move || item.read().account_id.clone())
                    name=Signal::derive(move || item.read().name.clone())
                    trigger=ActivateTrigger::Button
                />
            }
            .into_any()
        } else {
            view! { <span class=IN_STORAGE_CLASS>{copy::IN_STORAGE}</span> }.into_any()
        }
    };
    view! {
        <div class=SEALED_ITEM_CLASS>
            <TerminalLabel item=item />
            {action}
        </div>
    }
}

#[component]
fn TerminalLabel(item: Signal<ItemView>) -> impl IntoView {
    view! {
        <ItemLabel
            name=Signal::derive(move || item.read().name.clone())
            image_url=Signal::derive(move || item.read().image_url.clone())
            rarity_color=Signal::derive(move || item.read().rarity_color.clone())
            custom_name=Signal::derive(move || item.read().custom_name.clone())
            size=IMAGE_SIZE
        />
    }
}

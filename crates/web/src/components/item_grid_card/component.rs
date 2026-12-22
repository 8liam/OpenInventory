use super::config::{
    CARD_CLASS, CHECKBOX_CLASS, CHECKBOX_HIDDEN_CLASS, CHECKBOX_LABEL_CLASS, CHECKBOX_SHOWN_CLASS,
    CHECKED_CLASS, INSPECT_BUTTON_CLASS, MEDIA_CLASS, SELECT_LABEL, SELECTABLE_CLASS, THUMB_CLASS,
    TIER_BADGE_CLASS,
};
use super::details::card_details;
use crate::components::item_highlights::ItemTierBadge;
use crate::components::item_inspect::ItemInspectButton;
use crate::components::item_thumb::ItemThumb;
use crate::dom::{aria, controlled_checkbox};
use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use oi_core::cn;
use oi_core::items::listed_item::ListedItem;
use std::sync::Arc;

/// One item as a card: image, then name, price and highlights, with attachments, note and location
/// pinned below. The parts that show the item are drawn again only for another item, so selecting,
/// focusing or moving a card touches nothing but its attributes.
#[component]
pub fn ItemGridCard(
    #[prop(into)] item: Signal<Arc<ListedItem>>,
    #[prop(into)] currency: Signal<String>,
    show_location: bool,
    /// The holding account, shown ahead of the location in the all-accounts view.
    #[prop(optional, into)]
    account_name: MaybeProp<String>,
    #[prop(into)] index: Signal<usize>,
    /// Selection is on; the card toggles when activated.
    #[prop(optional)]
    selectable: bool,
    #[prop(optional, into)] checked: Signal<bool>,
    /// Shows the checkbox even without hover, once something is selected.
    #[prop(optional, into)]
    checkbox_visible: Signal<bool>,
    /// The card is the one Tab stops at.
    #[prop(into)]
    tabbable: Signal<bool>,
    #[prop(into)] on_toggle: Callback<()>,
    #[prop(into)] on_focus: Callback<()>,
    #[prop(into)] on_key_down: Callback<KeyboardEvent>,
) -> impl IntoView {
    let class = move || {
        cn!(
            CARD_CLASS,
            selectable.then_some(SELECTABLE_CLASS),
            checked.get().then_some(CHECKED_CLASS),
        )
    };
    let picture = move || {
        let item = item.get();
        view! {
            <ItemThumb
                image_url=item.image_url.clone()
                rarity_color=item.rarity_color.clone()
                class=THUMB_CLASS
            />
            <ItemTierBadge item=Arc::clone(&item) class=TIER_BADGE_CLASS />
            <ItemInspectButton item=item currency=currency.get() class=INSPECT_BUTTON_CLASS />
        }
    };
    let checkbox_class = move || {
        let visibility = if checked.get() || checkbox_visible.get() {
            CHECKBOX_SHOWN_CLASS
        } else {
            CHECKBOX_HIDDEN_CLASS
        };
        cn!(CHECKBOX_LABEL_CLASS, visibility)
    };
    let checkbox = selectable.then(|| {
        view! {
            // The card toggles too, so a click on the box or the room around it must not reach it.
            <label class=checkbox_class on:click=|event| event.stop_propagation()>
                <input
                    type="checkbox"
                    checked=checked.get_untracked()
                    prop:checked=checked
                    on:change=controlled_checkbox(
                        checked,
                        Callback::new(move |_| on_toggle.run(())),
                    )
                    on:click=|event| event.stop_propagation()
                    tabindex="-1"
                    aria-label=SELECT_LABEL
                    class=CHECKBOX_CLASS
                />
            </label>
        }
    });
    let on_click = move |_| {
        if selectable {
            on_toggle.run(());
        }
    };
    view! {
        <div
            role="gridcell"
            aria-selected=move || selectable.then(|| aria(checked.get()))
            data-card-index=index
            tabindex=move || if tabbable.get() { "0" } else { "-1" }
            on:focusin=move |_| on_focus.run(())
            on:keydown=move |event| on_key_down.run(event)
            on:click=on_click
            class=class
        >
            <div class=MEDIA_CLASS>{picture} {checkbox}</div>
            {move || card_details(&item.read(), &currency.read(), show_location, account_name)}
        </div>
    }
}

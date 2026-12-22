use super::config::{BUTTON_CLASS, BUTTON_LABEL, ICON_SIZE};
use crate::components::item_inspect_dialog::ItemInspectDialog;
use crate::dom::{focus_without_scroll, restore_lost_focus};
use crate::icons::{self, Icon};
use leptos::html;
use leptos::prelude::*;
use oi_core::items::inspect::can_inspect;
use oi_core::items::listed_item::ListedItem;
use std::sync::Arc;

/// Icon button that opens a 2D inspect card for a skin. Renders nothing for items with nothing to
/// inspect.
#[component]
pub fn ItemInspectButton(
    item: Arc<ListedItem>,
    /// Currency for prices on the card; they are left out without it.
    #[prop(optional, into)]
    currency: Option<String>,
    /// Positions the button inside its card or row.
    #[prop(optional, into)]
    class: Option<String>,
) -> impl IntoView {
    if !can_inspect(&item) {
        return None;
    }
    let open = RwSignal::new(false);
    let trigger = NodeRef::<html::Button>::new();
    let label = format!("{BUTTON_LABEL}: {}", item.name);
    let show = move |_| {
        // Pointer clicks can leave another control focused (Safari); showModal() remembers the
        // focused one.
        if let Some(trigger) = trigger.get_untracked() {
            focus_without_scroll(&trigger);
        }
        open.set(true);
    };
    let on_close = move |()| {
        open.set(false);
        restore_lost_focus(trigger.get_untracked().as_deref(), None);
    };
    let dialog = move || {
        open.get().then(|| {
            view! {
                <ItemInspectDialog
                    item=Arc::clone(&item)
                    nostrip:currency=currency.clone()
                    on_close=on_close
                />
            }
        })
    };
    // The dialog sits inside a selectable card or row, so its clicks and keys must not reach it.
    Some(view! {
        <span
            class=class
            on:click=|event| event.stop_propagation()
            on:keydown=|event| event.stop_propagation()
        >
            <button
                node_ref=trigger
                type="button"
                class=BUTTON_CLASS
                aria-label=label
                title=BUTTON_LABEL
                aria-haspopup="dialog"
                on:click=show
            >
                <Icon icon=&icons::SCAN_SEARCH size=ICON_SIZE />
            </button>
            {dialog}
        </span>
    })
}

use super::config::{BODY_CLASS, CLOSE_LABEL, DIALOG_CLASS, HEADER_CLASS, TITLE_CLASS};
use crate::components::button::{Button, ButtonVariant};
use crate::components::item_inspect_card::ItemInspectCard;
use crate::dom::{now_ms, use_id};
use leptos::ev::{MouseEvent, PointerEvent};
use leptos::html;
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use std::sync::Arc;

/// Modal around the inspect card. Escape, a click on the backdrop and the Close button all close
/// it.
#[component]
pub fn ItemInspectDialog(
    item: Arc<ListedItem>,
    #[prop(optional, into)] currency: Option<String>,
    #[prop(into)] on_close: Callback<()>,
) -> impl IntoView {
    let dialog = NodeRef::<html::Dialog>::new();
    let title_id = use_id();
    // A drag that starts inside the card and ends on the backdrop also fires a click on the dialog.
    let pressed_backdrop = StoredValue::new(false);
    // Read once on open, so the trade-lock line does not change under a card that is on screen.
    let now = now_ms();

    Effect::new(move |_| {
        if let Some(dialog) = dialog.get()
            && !dialog.open()
        {
            // Fails only for a dialog that is not on the page.
            let _ = dialog.show_modal();
        }
    });

    let close = move || {
        if let Some(dialog) = dialog.get_untracked() {
            dialog.close();
        }
    };
    let on_pointer_down = move |event: PointerEvent| {
        pressed_backdrop.set_value(event.target() == event.current_target());
    };
    let on_click = move |event: MouseEvent| {
        let started_on_backdrop = pressed_backdrop.get_value();
        pressed_backdrop.set_value(false);
        if started_on_backdrop && event.target() == event.current_target() {
            close();
        }
    };
    view! {
        <dialog
            node_ref=dialog
            class=DIALOG_CLASS
            aria-labelledby=title_id
            on:close=move |_| on_close.run(())
            on:pointerdown=on_pointer_down
            on:click=on_click
        >
            <div class=HEADER_CLASS>
                <h2 id=title_id class=TITLE_CLASS>
                    {item.name.clone()}
                </h2>
                <Button small=true variant=ButtonVariant::Ghost on:click=move |_| close()>
                    {CLOSE_LABEL}
                </Button>
            </div>
            <div class=BODY_CLASS>
                <ItemInspectCard item=item nostrip:currency=currency now=now />
            </div>
        </dialog>
    }
}

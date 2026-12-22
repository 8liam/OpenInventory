use super::config::{ICON, PREFIX, REMOVE_LABEL};
use crate::components::chip::Chip;
use leptos::prelude::*;

/// An item's note as a chip, removable when `on_remove` is given.
#[component]
pub fn ItemNoteChip(
    #[prop(into)] note: Signal<String>,
    #[prop(optional, into)] class: Signal<String>,
    #[prop(optional, into)] on_remove: Option<Callback<()>>,
    #[prop(optional, into)] removing: Signal<bool>,
) -> impl IntoView {
    view! {
        <Chip
            icon=ICON
            title=note
            class=class
            nostrip:on_remove=on_remove
            remove_label=REMOVE_LABEL
            removing=removing
        >
            <span class="sr-only">{PREFIX}</span>
            {note}
        </Chip>
    }
}

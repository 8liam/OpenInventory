use super::config::{
    ADD_LABEL, EDIT_LABEL, EDITOR, ERROR_CLASS, ICON_SIZE, OPEN_CLASS, ROOT_CLASS,
};
use crate::client::post_json;
use crate::components::inline_editor::{InlineEditor, use_inline_edit};
use crate::components::item_note_chip::ItemNoteChip;
use crate::icons::{self, Icon};
use leptos::prelude::*;
use oi_core::storage::config::storage_api::ITEM_NOTE;
use oi_core::storage::types::SetItemNoteRequest;
use oi_core::utils::js_text::js_trim;

/// Add, edit or clear the free-text note on one item. Saving refreshes data through the server's
/// push. Draw a new one for another item, so a draft never carries over.
#[component]
pub fn ItemNoteEditor(
    account_id: String,
    item_id: String,
    #[prop(into)] note: Signal<Option<String>>,
) -> impl IntoView {
    let edit = use_inline_edit();
    let post = Callback::new(move |note: String| {
        let request = SetItemNoteRequest {
            account_id: account_id.clone(),
            id: item_id.clone(),
            note,
        };
        edit.save(async move { Ok(post_json(ITEM_NOTE, &request).await?) });
    });
    let current = Signal::derive(move || note.get().unwrap_or_default());
    let save = move |()| {
        let draft = edit.draft.get_untracked();
        if js_trim(&draft) == current.get_untracked() {
            edit.stop();
        } else {
            post.run(draft);
        }
    };
    let has_note = Memo::new(move |_| note.read().is_some());
    let chip = move || {
        has_note.get().then(|| {
            view! {
                <ItemNoteChip
                    note=current
                    removing=edit.saving
                    on_remove=move |()| post.run(String::new())
                />
            }
        })
    };
    let message = move || {
        let error = edit.error.get().filter(|error| !error.is_empty());
        error.map(|error| {
            view! {
                <span role="alert" class=ERROR_CLASS>
                    {error}
                </span>
            }
        })
    };
    move || {
        if edit.editing.get() {
            view! { <InlineEditor edit=edit text=EDITOR on_save=save /> }.into_any()
        } else {
            view! {
                <div class=ROOT_CLASS>
                    <button
                        node_ref=edit.opener
                        type="button"
                        on:click=move |_| edit.start(current.get_untracked())
                        class=OPEN_CLASS
                    >
                        <Icon icon=&icons::NOTEBOOK_PEN size=ICON_SIZE />
                        {move || if has_note.get() { EDIT_LABEL } else { ADD_LABEL }}
                    </button>
                    {chip}
                    {message}
                </div>
            }
            .into_any()
        }
    }
}

use super::config::{EDIT_LABEL, EDITOR, ICON_BUTTON_CLASS, ICON_SIZE, NAME_CLASS, ROOT_CLASS};
use crate::components::inline_editor::{InlineEditor, use_inline_edit};
use crate::icons::{self, Icon};
use crate::signals::AsyncCallback;
use leptos::prelude::*;
use oi_core::utils::js_text::js_trim;

/// A storage unit's name, with a button that turns it into a field.
#[component]
pub fn UnitName(
    #[prop(into)] name: Signal<String>,
    /// Saves the new name; fails with a message for the user.
    #[prop(into)]
    on_rename: AsyncCallback<String>,
) -> impl IntoView {
    let edit = use_inline_edit();
    let save = move |()| {
        let next = js_trim(&edit.draft.read_untracked()).to_owned();
        if next.is_empty() || next == *name.read_untracked() {
            edit.stop();
        } else {
            edit.save(on_rename.run_with(next));
        }
    };
    move || {
        if edit.editing.get() {
            view! { <InlineEditor edit=edit text=EDITOR on_save=save /> }.into_any()
        } else {
            view! {
                <div class=ROOT_CLASS>
                    <p class=NAME_CLASS>{name}</p>
                    <button
                        node_ref=edit.opener
                        type="button"
                        aria-label=EDIT_LABEL
                        title=EDIT_LABEL
                        class=ICON_BUTTON_CLASS
                        on:click=move |_| edit.start(name.get_untracked())
                    >
                        <Icon icon=&icons::PENCIL size=ICON_SIZE />
                    </button>
                </div>
            }
            .into_any()
        }
    }
}

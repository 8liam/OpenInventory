use super::config::{CANCEL_KEY, ERROR_CLASS, ICON_SIZE, ROW_CLASS};
use super::state::InlineEdit;
use crate::dom::{after_render, controlled_input, focus};
use crate::icons::{self, Icon};
use leptos::html::Input;
use leptos::prelude::*;

/// What an `InlineEditor` says and looks like.
#[derive(Clone, Copy, Debug)]
pub struct InlineEditorText {
    pub input_label: &'static str,
    pub placeholder: Option<&'static str>,
    /// Shown while the pointer rests on the field.
    pub hint: Option<&'static str>,
    pub save_label: &'static str,
    pub cancel_label: &'static str,
    pub max_length: usize,
    pub form_class: &'static str,
    pub input_class: &'static str,
    pub icon_button_class: &'static str,
}

/// The open editor: a field with Save and Cancel. Enter saves, Escape cancels.
#[component]
pub fn InlineEditor(
    edit: InlineEdit,
    text: InlineEditorText,
    #[prop(into)] on_save: Callback<()>,
) -> impl IntoView {
    let InlineEdit {
        draft,
        saving,
        error,
        ..
    } = edit;
    let input = NodeRef::<Input>::new();
    after_render(move || {
        if let Some(input) = input.try_get_untracked().flatten() {
            focus(&input);
        }
    });
    let submit = move |event: web_sys::SubmitEvent| {
        event.prevent_default();
        if !saving.get_untracked() {
            on_save.run(());
        }
    };
    let message = move || {
        let error = error.get().filter(|error| !error.is_empty());
        error.map(|error| {
            view! {
                <p role="alert" class=ERROR_CLASS>
                    {error}
                </p>
            }
        })
    };
    view! {
        <form class=text.form_class on:submit=submit>
            <div class=ROW_CLASS>
                <input
                    node_ref=input
                    aria-label=text.input_label
                    placeholder=text.placeholder
                    title=text.hint
                    value=draft.get_untracked()
                    prop:value=draft
                    maxlength=text.max_length
                    disabled=saving
                    on:input=controlled_input(
                        draft.into(),
                        Callback::new(move |text| draft.set(text)),
                    )
                    on:keydown=move |event| {
                        if event.key() == CANCEL_KEY {
                            edit.stop();
                        }
                    }
                    class=text.input_class
                />
                <button
                    type="submit"
                    aria-label=text.save_label
                    title=text.save_label
                    disabled=saving
                    class=text.icon_button_class
                >
                    <Icon icon=&icons::CHECK size=ICON_SIZE />
                </button>
                <button
                    type="button"
                    aria-label=text.cancel_label
                    title=text.cancel_label
                    disabled=saving
                    class=text.icon_button_class
                    on:click=move |_| edit.stop()
                >
                    <Icon icon=&icons::X size=ICON_SIZE />
                </button>
            </div>
            {message}
        </form>
    }
}

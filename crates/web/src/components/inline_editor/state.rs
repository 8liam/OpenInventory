use crate::dom::{after_render, restore_lost_focus};
use crate::signals::Outcome;
use leptos::html;
use leptos::prelude::*;
use leptos::task::spawn_local;
use std::future::Future;

/// Whether the text is being edited, and how saving it goes.
#[derive(Clone, Copy)]
pub struct InlineEdit {
    pub editing: RwSignal<bool>,
    pub draft: RwSignal<String>,
    pub saving: RwSignal<bool>,
    pub error: RwSignal<Option<String>>,
    /// The button that opens the editor.
    pub opener: NodeRef<html::Button>,
}

pub fn use_inline_edit() -> InlineEdit {
    let edit = InlineEdit {
        editing: RwSignal::new(false),
        draft: RwSignal::new(String::new()),
        saving: RwSignal::new(false),
        error: RwSignal::new(None),
        opener: NodeRef::new(),
    };
    // Closing the editor removes the focused field; hand focus back to the button that opened it.
    Effect::new(move |was: Option<bool>| {
        let editing = edit.editing.get();
        if was == Some(true) && !editing {
            after_render(move || {
                let opener = edit.opener.try_get_untracked().flatten();
                restore_lost_focus(opener.as_deref().map(AsRef::as_ref), None);
            });
        }
        editing
    });
    edit
}

impl InlineEdit {
    pub fn start(self, text: String) {
        self.draft.set(text);
        self.editing.set(true);
    }

    pub fn stop(self) {
        self.editing.set(false);
        self.error.set(None);
    }

    /// Runs `save` and closes the editor, or keeps it open with the reason it failed.
    pub fn save(self, save: impl Future<Output = Outcome> + 'static) {
        self.saving.set(true);
        self.error.set(None);
        spawn_local(async move {
            let outcome = save.await;
            // The editor may be gone by now, and its signals with it: hence the `try_` forms.
            match outcome {
                Ok(()) => drop(self.editing.try_set(false)),
                Err(message) => drop(self.error.try_set(Some(message))),
            }
            self.saving.try_set(false);
        });
    }
}

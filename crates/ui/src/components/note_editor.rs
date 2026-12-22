use super::chip::Chip;
use super::icon::icon;
use super::inline_editor::{EditorOptions, InlineEditor};
use super::text::text;
use crate::assets::icons;
use crate::components::button::pressable;
use crate::state::post_json;
use crate::theme::colors;
use gpui::{
    Context, Entity, IntoElement, Render, SharedString, Subscription, Window, div, prelude::*, px,
};
use oi_core::items::listed_item::ListedItem;
use oi_core::storage::config::{storage_api, storage_limits};
use oi_core::storage::types::SetItemNoteRequest;
use oi_core::utils::js_text::js_trim;

const ADD: &str = "Add note";
const EDIT: &str = "Edit note";
const REMOVE: &str = "Remove note";
const GROUP: &str = "note";
const ICON_SIZE: f32 = 13.0;
const OPTIONS: EditorOptions = EditorOptions {
    label: "Item note",
    save: "Save note",
    placeholder: "Note to yourself about this item",
    max_length: storage_limits::ITEM_NOTE_MAX_LENGTH,
    height: px(32.0),
    button_side: px(28.0),
    max_width: Some(px(448.0)),
    change: note_to_save,
};

/// The server trims what it gets, so spaces around the same words change nothing. An empty text
/// removes the note.
fn note_to_save(draft: &str, saved: &str) -> Option<String> {
    (js_trim(draft) != saved).then(|| draft.to_owned())
}

/// Adds, changes or removes the note on one item.
pub struct NoteEditor {
    account_id: String,
    item_id: String,
    note: Option<SharedString>,
    editor: Entity<InlineEditor>,
    _watch: Subscription,
}

impl NoteEditor {
    pub fn new(item: &ListedItem, cx: &mut Context<Self>) -> Self {
        let (account_id, id) = (item.account_id.clone(), item.id.clone());
        let save = move |note: String, cx: &gpui::App| {
            let request = SetItemNoteRequest {
                account_id: account_id.clone(),
                id: id.clone(),
                note,
            };
            post_json(storage_api::ITEM_NOTE.to_owned(), &request, cx)
        };
        let note = item.note.clone().map(SharedString::from);
        let saved = note.clone().unwrap_or_default();
        let editor = cx.new(|cx| InlineEditor::new(OPTIONS, saved, save, cx));
        Self {
            account_id: item.account_id.clone(),
            item_id: item.id.clone(),
            note,
            _watch: cx.observe(&editor, |_, _, cx| cx.notify()),
            editor,
        }
    }

    /// Wherever the item is: a note half written stays when its item is moved.
    pub fn is_for(&self, item: &ListedItem) -> bool {
        self.account_id == item.account_id && self.item_id == item.id
    }

    /// The same item after a refresh, whose note may be another.
    pub fn set_item(&mut self, item: &ListedItem, cx: &mut Context<Self>) {
        self.note = item.note.clone().map(SharedString::from);
        let saved = self.note.clone().unwrap_or_default();
        self.editor.update(cx, |editor, _| editor.set_saved(saved));
        cx.notify();
    }

    fn chip(&self, note: SharedString, cx: &mut Context<Self>) -> Chip {
        let remove = cx.listener(|this, _, window, cx| {
            this.editor.update(cx, |editor, cx| {
                editor.save(String::new(), window, cx);
            });
        });
        Chip::new("note", note)
            .icon(icons::NOTE)
            .removing(self.editor.read(cx).is_saving())
            .on_remove(REMOVE, remove)
    }
}

impl Render for NoteEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let line = div().flex().min_w(px(0.0)).items_center().gap(px(8.0));
        if self.editor.read(cx).is_open() {
            return line.child(self.editor.clone());
        }
        let colors = colors(cx);
        let label = if self.note.is_some() { EDIT } else { ADD };
        let drawing = icon(icons::NOTE, ICON_SIZE, colors.muted_foreground);
        let open = pressable("open", label, cx)
            .track_focus(self.editor.read(cx).button())
            .group(GROUP)
            .flex()
            .flex_none()
            .items_center()
            .gap(px(6.0))
            .rounded_sm()
            .text_color(colors.muted_foreground)
            .hover(|style| style.text_color(colors.foreground))
            .child(drawing.group_hover(GROUP, |style| style.text_color(colors.foreground)))
            .child(text(label))
            .on_click(cx.listener(|this, _, window, cx| {
                this.editor.update(cx, |editor, cx| editor.open(window, cx));
            }));
        let chip = self.note.clone().map(|note| self.chip(note, cx));
        line.child(open)
            .children(chip)
            .children(self.editor.read(cx).error(cx))
    }
}

#[cfg(test)]
mod tests {
    use super::note_to_save;

    #[test]
    fn only_other_words_are_saved_and_the_server_trims_them() {
        assert_eq!(note_to_save(" Keep ", "Keep"), None);
        assert_eq!(note_to_save("  ", ""), None);
        assert_eq!(note_to_save(" Sell ", "Keep").as_deref(), Some(" Sell "));
        assert_eq!(note_to_save("", "Keep").as_deref(), Some(""));
    }
}

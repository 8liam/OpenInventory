use crate::components::inline_editor::InlineEditorText;
use oi_core::storage::config::storage_limits::ITEM_NOTE_MAX_LENGTH;

pub const ICON_SIZE: u32 = 13;
pub const ADD_LABEL: &str = "Add note";
pub const EDIT_LABEL: &str = "Edit note";
pub const INPUT_LABEL: &str = "Item note";
pub const SAVE_LABEL: &str = "Save note";
pub const CANCEL_LABEL: &str = "Cancel";

pub const ROOT_CLASS: &str = "flex min-w-0 items-center gap-2";
pub const OPEN_CLASS: &str =
    "inline-flex shrink-0 items-center gap-1.5 text-muted-foreground hover:text-foreground";
pub const ERROR_CLASS: &str = "text-xs text-destructive";

pub const EDITOR: InlineEditorText = InlineEditorText {
    input_label: INPUT_LABEL,
    placeholder: Some("Note to yourself about this item"),
    hint: Some("Leave it empty to remove the note."),
    save_label: SAVE_LABEL,
    cancel_label: CANCEL_LABEL,
    max_length: ITEM_NOTE_MAX_LENGTH,
    form_class: "min-w-0",
    input_class: "h-8 min-w-0 flex-1 rounded border bg-background px-2 text-sm focus-visible:border-accent-ink sm:max-w-md",
    icon_button_class: "grid size-7 shrink-0 place-items-center rounded text-muted-foreground hover:bg-muted hover:text-foreground disabled:opacity-50",
};

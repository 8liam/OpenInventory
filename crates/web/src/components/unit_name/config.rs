use crate::components::inline_editor::InlineEditorText;
use oi_core::storage::config::storage_limits::UNIT_NAME_MAX_LENGTH;

pub const ICON_SIZE: u32 = 13;
pub const EDIT_LABEL: &str = "Rename storage unit";
pub const SAVE_LABEL: &str = "Save name";
pub const CANCEL_LABEL: &str = "Cancel";
pub const INPUT_LABEL: &str = "Storage unit name";

pub const ROOT_CLASS: &str = "flex min-w-0 items-center gap-1";
pub const NAME_CLASS: &str = "truncate font-medium";
pub const ICON_BUTTON_CLASS: &str = "pointer-events-auto grid size-6 shrink-0 place-items-center rounded text-muted-foreground hover:bg-muted hover:text-foreground disabled:opacity-50";

pub const EDITOR: InlineEditorText = InlineEditorText {
    input_label: INPUT_LABEL,
    placeholder: None,
    hint: None,
    save_label: SAVE_LABEL,
    cancel_label: CANCEL_LABEL,
    max_length: UNIT_NAME_MAX_LENGTH,
    form_class: "pointer-events-auto min-w-0",
    input_class: "h-7 min-w-0 flex-1 rounded border bg-background px-2 text-sm focus-visible:border-accent-ink",
    icon_button_class: ICON_BUTTON_CLASS,
};

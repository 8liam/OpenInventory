//! Text that is edited where it stands: a storage unit's name, an item's note.

mod component;
mod config;
mod state;

pub use component::{InlineEditor, InlineEditorText};
pub use state::{InlineEdit, use_inline_edit};

use gpui::{Pixels, SharedString, px};

/// A field in a toolbar, and its touch-sized version in a narrow window.
pub const TOOLBAR_HEIGHT: Pixels = px(32.0);
pub const NARROW_HEIGHT: Pixels = px(36.0);
/// In a narrow window, as in the React app, where iOS would zoom in on anything smaller.
pub const NARROW_TEXT_SIZE: Pixels = px(16.0);
pub const CLEAR_SIZE: f32 = 12.0;
pub const CLEAR_SIDE: Pixels = px(20.0);
pub const CLEAR: &str = "Clear";
pub const ERROR_GAP: Pixels = px(4.0);
/// What a hidden character looks like.
pub const MASK: &str = "\u{2022}";

/// What a field is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FieldKind {
    #[default]
    Text,
    /// Has a button that empties it, and Escape does the same.
    Search,
    /// Takes digits, one point and a minus in front. See `TextField::number`.
    Number,
    /// Shows dots. Its text cannot be copied, and screen readers do not get it.
    Hidden,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum FieldLook {
    /// Beside buttons and selects.
    #[default]
    Toolbar,
    /// Smaller corners and larger words, for a name or a note. The height is the caller's.
    Inline(Pixels),
    /// Only the words, for a field inside something that has a frame.
    Bare,
}

/// `FieldOptions { kind: FieldKind::Search, ..FieldOptions::new("Search items") }`
#[derive(Clone, Debug, Default)]
pub struct FieldOptions {
    /// What screen readers call the field.
    pub label: SharedString,
    pub placeholder: SharedString,
    pub kind: FieldKind,
    pub look: FieldLook,
    /// In UTF-16 units, like `maxLength` in HTML and the checks on the server.
    pub max_length: Option<usize>,
}

impl FieldOptions {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }
}

//! What keys do in the whole app. GPUI leaves all of this to the app, even moving the focus.
//!
//! A key becomes an action here, and the element nearest to the focus that handles the action gets
//! it. So Escape in a list that is open in a dialog closes the list, and the next one the dialog.

use gpui::{App, KeyBinding, actions};

actions!(
    openinventory,
    [
        FocusNext,
        FocusPrevious,
        /// Closes what is open nearest to the focus.
        Dismiss,
        ListNext,
        ListPrevious,
        ListFirst,
        ListLast,
        ListChoose,
    ]
);

/// The key context of an open list that has the focus itself.
pub const LIST: &str = "OptionList";
/// The key context of an open list with a search field, which has the focus.
pub const SEARCHED_LIST: &str = "SearchedList";
/// The editor of a text field sets this context. Home, End and Space keep their meaning in it.
const EDITOR_IN_LIST: &str = "SearchedList > Input";

/// Has to come after `gpui_base::init`, because of two bindings for one place the later one counts.
pub fn bind(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("tab", FocusNext, None),
        KeyBinding::new("shift-tab", FocusPrevious, None),
        KeyBinding::new("escape", Dismiss, None),
        KeyBinding::new("down", ListNext, Some(LIST)),
        KeyBinding::new("up", ListPrevious, Some(LIST)),
        KeyBinding::new("home", ListFirst, Some(LIST)),
        KeyBinding::new("end", ListLast, Some(LIST)),
        KeyBinding::new("enter", ListChoose, Some(LIST)),
        KeyBinding::new("space", ListChoose, Some(LIST)),
        KeyBinding::new("down", ListNext, Some(EDITOR_IN_LIST)),
        KeyBinding::new("up", ListPrevious, Some(EDITOR_IN_LIST)),
        KeyBinding::new("enter", ListChoose, Some(EDITOR_IN_LIST)),
    ]);
}

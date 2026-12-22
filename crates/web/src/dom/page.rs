use leptos::prelude::window;

/// Loads the page again, for a way out of what the running app cannot fix.
pub fn reload_page() {
    // Refused only while the page is already being unloaded.
    let _ = window().location().reload();
}

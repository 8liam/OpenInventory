use crate::dom::{Guard, Phase, listen};
use crate::signals::set_if_new;
use leptos::prelude::*;
use web_sys::{Event, VisibilityState};

fn is_page_visible() -> bool {
    document().visibility_state() == VisibilityState::Visible
}

/// Whether this tab is in the foreground. Background polling should pause while false.
pub fn use_page_visible() -> Signal<bool> {
    let visible = RwSignal::new(is_page_visible());
    listen(
        &document(),
        "visibilitychange",
        Phase::Bubble,
        move |_: Event| set_if_new(visible, is_page_visible()),
    )
    .until_cleanup();
    visible.into()
}

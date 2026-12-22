use super::config::{COLLAPSED_CLASS, COLLAPSED_GAP_CLASS, DURATION, OPEN_CLASS, ROOT_CLASS};
use crate::dom::{Guard, aria, timeout};
use leptos::ev::TransitionEvent;
use leptos::prelude::*;
use oi_core::cn;

/// Expands and collapses its content with a height + fade transition instead of popping in. The
/// content stays mounted while the panel closes; content that depends on what is open should hold
/// on to its last value until then.
#[component]
pub fn Reveal(#[prop(into)] open: Signal<bool>, children: ChildrenFn) -> impl IntoView {
    let open = Memo::new(move |_| open.get());
    let mounted = RwSignal::new(open.get_untracked());
    let settled = RwSignal::new(false);
    let showing = Memo::new(move |_| open.get() || mounted.get());

    Effect::new(move |_| {
        if open.get() {
            mounted.set(true);
        } else {
            settled.set(false);
            timeout(DURATION, move || mounted.set(false)).until_cleanup();
        }
    });

    let root_class = move || {
        if open.get() {
            cn!(ROOT_CLASS, OPEN_CLASS)
        } else {
            cn!(ROOT_CLASS, COLLAPSED_CLASS, COLLAPSED_GAP_CLASS)
        }
    };
    // Clip only while animating so the destination dropdown can overflow when open.
    let content_class = move || {
        let open = open.get();
        let overflow = if open && settled.get() {
            "overflow-visible"
        } else {
            "overflow-hidden"
        };
        cn!(
            "min-h-0",
            overflow,
            open.then_some("motion-reduce:overflow-visible")
        )
    };
    let on_transition_end = move |event: TransitionEvent| {
        if event.target() == event.current_target() && open.get_untracked() {
            settled.set(true);
        }
    };
    view! {
        <div
            inert=move || !open.get()
            aria-hidden=move || aria(!open.get())
            class=root_class
            style=format!("transition-duration: {}ms", DURATION.as_millis())
            on:transitionend=on_transition_end
        >
            <div class=content_class>{move || showing.get().then(|| children())}</div>
        </div>
    }
}

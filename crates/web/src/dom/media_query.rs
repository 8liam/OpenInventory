use super::{Guard, Phase, listen};
use leptos::prelude::{Set, Signal, signal, window};
use web_sys::Event;

/// Whether a CSS media query matches, kept current. For layouts that need different columns,
/// not just different classes.
pub fn use_media_query(query: &str) -> Signal<bool> {
    let Ok(Some(list)) = window().match_media(query) else {
        return Signal::stored(false);
    };
    let (matches, set_matches) = signal(list.matches());
    let source = list.clone();
    listen(&list, "change", Phase::Bubble, move |_: Event| {
        set_matches.set(source.matches());
    })
    .until_cleanup();
    matches.into()
}

//! Pieces of view passed around as values.

use crate::dom::{after_render, restore_lost_focus};
use leptos::prelude::*;
use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;
use std::sync::Arc;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

/// View content held in a prop or a data structure, such as an option's leading dot. It can be
/// rendered any number of times; two slots are equal when they came from the same closure, so
/// data holding one still works in a `Memo`.
#[derive(Clone)]
pub struct Slot(Arc<dyn Fn() -> AnyView + Send + Sync>);

impl Slot {
    pub fn new<V: IntoView + 'static>(render: impl Fn() -> V + Send + Sync + 'static) -> Self {
        Self(Arc::new(move || render().into_any()))
    }

    pub fn render(&self) -> AnyView {
        (self.0)()
    }
}

impl<F, V> From<F> for Slot
where
    F: Fn() -> V + Send + Sync + 'static,
    V: IntoView + 'static,
{
    fn from(render: F) -> Self {
        Self::new(render)
    }
}

impl PartialEq for Slot {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl fmt::Debug for Slot {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("Slot")
    }
}

/// Optional text as React's `{text && ...}` sees it: empty text counts as none.
pub fn shown(text: MaybeProp<String>) -> Option<String> {
    text.get().filter(|text| !text.is_empty())
}

/// A list whose rows stay the same elements for as long as their key is there, as with
/// React's `key`. Each row gets its item as a signal, so new data changes only what it touches.
/// A focused row that has to move keeps its focus, which React sees to as well.
pub fn keyed<T, K, V>(
    items: Signal<Vec<T>>,
    key: impl Fn(usize, &T) -> K + Copy + Send + Sync + 'static,
    row: impl Fn(Signal<T>) -> V + Clone + Send + 'static,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
    K: Clone + Eq + Hash + Send + Sync + 'static,
    V: IntoView + 'static,
{
    let entries = move || {
        restore_focus_after_render();
        let items = items.get().into_iter().enumerate();
        items
            .map(|(index, item)| (key(index, &item), item))
            .collect::<Vec<_>>()
    };
    // Worked out once per change, so a row need not go through the list to find its item.
    let places = Memo::new(move |_| {
        let mut places = HashMap::new();
        for (index, item) in items.read().iter().enumerate() {
            places.entry(key(index, item)).or_insert(index);
        }
        places
    });
    let children = move |(own, first): (K, T)| {
        let item = Memo::new(move |previous: Option<&T>| {
            let items = items.read();
            let now = places.read().get(&own).and_then(|place| items.get(*place));
            // A row whose item is gone keeps the last one until it is removed.
            now.or(previous).unwrap_or(&first).clone()
        });
        row(item.into())
    };
    view! { <For each=entries key=|(key, _)| key.clone() children=children /> }
}

/// Browsers drop focus from an element that is put somewhere else in the document.
fn restore_focus_after_render() {
    let focused = document().active_element();
    if let Some(focused) = focused.and_then(|element| element.dyn_into::<HtmlElement>().ok()) {
        after_render(move || restore_lost_focus(Some(&focused), None));
    }
}

/// `content` made anew whenever `key` changes, as a React element with another `key` is: new
/// elements as well as new state. A closure that returns the same type of view does not do that:
/// Leptos keeps its elements and only updates them.
pub fn renewed<K, V>(
    key: impl Into<Signal<K>>,
    content: impl Fn(K) -> V + Clone + Send + 'static,
) -> impl IntoView
where
    K: Clone + Eq + Hash + Send + Sync + 'static,
    V: IntoView + 'static,
{
    let key = key.into();
    view! { <For each=move || [key.get()] key=K::clone children=content /> }
}

/// Draws `content` for as long as `value` holds something. A new value reaches the content through
/// its signal and leaves its elements, and what the user did to them, in place.
pub fn while_some<T, V>(
    value: impl Into<Signal<Option<T>>>,
    content: impl Fn(Signal<T>) -> V + Send + 'static,
) -> impl IntoView
where
    T: Clone + PartialEq + Send + Sync + 'static,
    V: IntoView + 'static,
{
    let value = value.into();
    let present = Memo::new(move |_| value.read().is_some());
    move || {
        let first = if present.get() {
            value.get_untracked()
        } else {
            None
        };
        first.map(|first| {
            // The last value stays until the content is gone.
            let current = Memo::new(move |shown: Option<&T>| {
                let shown = || shown.unwrap_or(&first).clone();
                value.get().unwrap_or_else(shown)
            });
            content(current.into())
        })
    }
}

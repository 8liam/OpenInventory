//! Pieces of view passed around as values.

use leptos::prelude::{AnyView, Get, IntoAny, IntoView, MaybeProp};
use std::fmt;
use std::sync::Arc;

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

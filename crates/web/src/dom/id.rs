use leptos::prelude::IntoAttributeValue;
use std::fmt;
use std::sync::atomic::{AtomicU32, Ordering};

static NEXT: AtomicU32 = AtomicU32::new(0);

/// An id for wiring labels and descriptions to their control, unique on the page. It is `Copy`
/// and can be used as an attribute as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Id(u32);

/// The Leptos counterpart of `useId`.
pub fn use_id() -> Id {
    Id(NEXT.fetch_add(1, Ordering::Relaxed))
}

impl fmt::Display for Id {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "_r_{}_", self.0)
    }
}

impl IntoAttributeValue for Id {
    type Output = String;

    fn into_attribute_value(self) -> String {
        self.to_string()
    }
}

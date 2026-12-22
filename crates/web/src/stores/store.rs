use crate::dom::{read_stored, write_stored};
use leptos::prelude::*;
use std::sync::LazyLock;

/// A value kept in `localStorage`, under the key and in the format the TypeScript app used.
pub trait Persisted: PartialEq + Send + Sync + Sized + 'static {
    const KEY: &'static str;

    /// Reads what was stored. Anything unusable becomes the default.
    fn parse(stored: Option<&str>) -> Self;

    /// The text to store. `None` leaves what is there alone.
    fn to_stored(&self) -> Option<String>;
}

/// One persisted value for the whole app, loaded when it is first read.
pub struct Store<T: Persisted>(LazyLock<ArcRwSignal<T>>);

impl<T: Persisted> Store<T> {
    #[expect(
        clippy::new_without_default,
        reason = "stores are statics, and `default` is not const"
    )]
    pub const fn new() -> Self {
        Self(LazyLock::new(|| {
            ArcRwSignal::new(T::parse(read_stored(T::KEY).as_deref()))
        }))
    }

    /// Reads the value and subscribes the caller to it.
    pub fn with<U>(&self, read: impl FnOnce(&T) -> U) -> U {
        self.0.with(read)
    }

    pub fn with_untracked<U>(&self, read: impl FnOnce(&T) -> U) -> U {
        self.0.with_untracked(read)
    }

    /// Stores `value`, and tells the subscribers when it is another one.
    pub fn set(&self, value: T) {
        if let Some(stored) = value.to_stored() {
            write_stored(T::KEY, &stored);
        }
        self.0.maybe_update(|current| {
            let differs = *current != value;
            *current = value;
            differs
        });
    }
}

impl<T: Persisted + Copy> Store<T> {
    pub fn get(&self) -> T {
        self.0.get()
    }

    pub fn get_untracked(&self) -> T {
        self.0.get_untracked()
    }
}

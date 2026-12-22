//! Small additions to Leptos' signals.

use leptos::prelude::{RwSignal, StoredValue, Update, WithValue};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// Writes `value` only when it differs, as React's `setState` does. A plain `set` runs every
/// subscriber again even for an equal value.
pub fn set_if_new<T: PartialEq + Send + Sync + 'static>(signal: RwSignal<T>, value: T) {
    signal.maybe_update(|current| {
        let differs = *current != value;
        if differs {
            *current = value;
        }
        differs
    });
}

/// What an async handler ends with: done, or a message to show.
pub type Outcome = Result<(), String>;
type PendingOutcome = Pin<Box<dyn Future<Output = Outcome>>>;

/// A handler that takes its time, such as a request; the counterpart of a prop typed
/// `() => Promise<void>`. Any closure returning a future of an `Outcome` converts into one.
#[derive(Clone, Copy)]
pub struct AsyncCallback(StoredValue<Arc<dyn Fn() -> PendingOutcome + Send + Sync>>);

impl<F, Pending> From<F> for AsyncCallback
where
    F: Fn() -> Pending + Send + Sync + 'static,
    Pending: Future<Output = Outcome> + 'static,
{
    fn from(handler: F) -> Self {
        Self(StoredValue::new(Arc::new(move || Box::pin(handler()))))
    }
}

impl AsyncCallback {
    pub fn run(self) -> PendingOutcome {
        let handler = self.0.with_value(Arc::clone);
        handler()
    }
}

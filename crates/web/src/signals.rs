//! Small additions to Leptos' signals.

use leptos::prelude::{Get, GetUntracked, Memo, RwSignal, Signal, StoredValue, Update, WithValue};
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

/// The data of a view that stays mounted while newer data loads. Such a view exists only while
/// there is data, but it can be asked once more in the moment between the data going away and the
/// view's removal; it then sees the last data there was. `None` when there is nothing to show yet.
pub fn latest<T: Send + Sync + 'static>(
    data: impl Into<Signal<Option<Arc<T>>>>,
) -> Option<Signal<Arc<T>>> {
    let data = data.into();
    let first = data.get_untracked()?;
    let latest = Memo::new_with_compare(
        move |previous: Option<&Arc<T>>| {
            let newest = data.get().or_else(|| previous.cloned());
            newest.unwrap_or_else(|| Arc::clone(&first))
        },
        |before, now| match (before, now) {
            (Some(before), Some(now)) => !Arc::ptr_eq(before, now),
            _ => true,
        },
    );
    Some(latest.into())
}

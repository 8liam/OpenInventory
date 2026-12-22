//! Small additions to Leptos' signals.

use crate::dom::{Guard, Timer, next_frame, timeout};
use leptos::prelude::*;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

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
/// `() => Promise<void>`, or `(input) => Promise<void>`. Any closure returning a future of an
/// `Outcome` converts into one.
pub struct AsyncCallback<In: 'static = ()>(StoredValue<Arc<Handler<In>>>);

type Handler<In> = dyn Fn(In) -> PendingOutcome + Send + Sync;

impl<In> Clone for AsyncCallback<In> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<In> Copy for AsyncCallback<In> {}

impl<F, Pending> From<F> for AsyncCallback
where
    F: Fn() -> Pending + Send + Sync + 'static,
    Pending: Future<Output = Outcome> + 'static,
{
    fn from(handler: F) -> Self {
        Self(StoredValue::new(Arc::new(move |()| Box::pin(handler()))))
    }
}

impl<F, Pending> From<F> for AsyncCallback<String>
where
    F: Fn(String) -> Pending + Send + Sync + 'static,
    Pending: Future<Output = Outcome> + 'static,
{
    fn from(handler: F) -> Self {
        Self(StoredValue::new(Arc::new(move |text| {
            Box::pin(handler(text))
        })))
    }
}

impl AsyncCallback {
    pub fn run(self) -> PendingOutcome {
        self.run_with(())
    }
}

impl<In> AsyncCallback<In> {
    pub fn run_with(self, input: In) -> PendingOutcome {
        let handler = self.0.with_value(Arc::clone);
        handler(input)
    }
}

/// A list of shared rows. It counts as changed only when it holds other rows, told apart by their
/// `Arc`; comparing what is in thousands of them would cost more than it saves.
pub fn row_memo<R: Send + Sync + 'static>(
    compute: impl Fn(&[Arc<R>]) -> Vec<Arc<R>> + Send + Sync + 'static,
) -> Memo<Vec<Arc<R>>> {
    Memo::new_with_compare(
        move |before: Option<&Vec<Arc<R>>>| compute(before.map_or(&[], Vec::as_slice)),
        |before, now| match (before, now) {
            (Some(before), Some(now)) => {
                before.len() != now.len() || !before.iter().zip(now).all(|(a, b)| Arc::ptr_eq(a, b))
            }
            _ => true,
        },
    )
}

/// `value`, but only once the browser has painted what the change itself did, and only the last of
/// several changes in a row: `useDeferredValue`. A search field uses it, so a letter shows at once
/// and the long list behind it follows.
pub fn deferred<T: Clone + PartialEq + Send + Sync + 'static>(value: Signal<T>) -> Signal<T> {
    let shown = RwSignal::new(value.get_untracked());
    let after_paint = StoredValue::new_local(None::<Timer>);
    Effect::new(move |_| {
        let value = value.get();
        // A run before this one that has not finished is cancelled here.
        after_paint.set_value(None);
        next_frame(move || {
            let show = move || set_if_new(shown, value);
            after_paint.set_value(Some(timeout(Duration::ZERO, show)));
        })
        .until_cleanup();
    });
    shown.into()
}

/// Reruns the effect this is called in whenever `signal` changes. `track()` does not do that for a
/// memo nobody reads: it has never run, so it does not know what it depends on.
pub fn depend_on(signal: &impl With) {
    signal.with(|_| ());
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

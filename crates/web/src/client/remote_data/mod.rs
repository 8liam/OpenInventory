//! A page's data: fetched, cached, refetched when the server says it changed, and never blanked
//! while a newer copy is on its way.

mod cache;
mod schedule;
mod types;

pub use cache::clear_cache;
pub use types::{Remote, RemoteData, RemoteStatus};

use super::request::{Abort, RequestError, get_json};
use super::stale_data::{StaleLoad, clear_stale, mark_stale};
use super::use_page_visible;
use crate::dom::{Guard, Id, Timer, now_ms, timeout, use_id};
use cache::{Response, read_cache, write_cache};
use leptos::prelude::*;
use leptos::task::spawn_local;
use oi_core::storage::config::remote_data::SCOPE_PARAM;
use schedule::Schedule;
use serde::de::DeserializeOwned;
use std::sync::Arc;
use url::form_urlencoded;

/// What to show when the path changes, until the new path's data is there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PreviousPath {
    /// The data of the previous path, such as a table under a new filter.
    #[default]
    Keep,
    /// Loading, for data that would be wrong under the new path.
    Discard,
}

/// GETs `path`. A changed `path` (user action) and the first load fetch at once; a changed
/// `revision` alone refetches debounced, and is deferred while the tab is hidden (one catch-up
/// fetch runs when it returns). Cached data for `path` shows immediately and is revalidated;
/// previous data for the same account stays on screen during a refetch so the UI never flashes
/// empty, but another account's data never does. Without a path nothing is fetched.
///
/// Read one path as one type everywhere: responses are shared between pages.
pub fn use_remote_data<T>(
    path: impl Into<Signal<Option<String>>>,
    revision: impl Into<Signal<u64>>,
) -> Remote<T>
where
    T: DeserializeOwned + Send + Sync + 'static,
{
    use_remote_data_with(path, revision, PreviousPath::Keep)
}

/// `use_remote_data` with a say in what a changed `path` shows until its data arrives.
pub fn use_remote_data_with<T>(
    path: impl Into<Signal<Option<String>>>,
    revision: impl Into<Signal<u64>>,
    previous: PreviousPath,
) -> Remote<T>
where
    T: DeserializeOwned + Send + Sync + 'static,
{
    let (path, revision) = (path.into(), revision.into());
    let path = Memo::new(move |_| path.get());
    let revision = Memo::new(move |_| revision.get());
    let visible = use_page_visible();
    let loaded = RwSignal::new(Loaded::at(path.get_untracked()));
    let schedule = StoredValue::new(Schedule::default());
    let attempt = RwSignal::new(());
    let loader = Loader {
        loaded,
        schedule,
        attempt,
        stale_key: use_id(),
        refresh: Callback::new(move |()| {
            schedule.update_value(Schedule::retry_now);
            attempt.notify();
        }),
    };
    // A page that goes away no longer has anything stale to report.
    on_cleanup(move || clear_stale(loader.stale_key));
    Effect::new(move |_| {
        loader.attempt.track();
        loader.sync(path.get(), revision.get(), visible.get());
    });
    let data = Memo::new(move |_| shown(path.read().as_deref(), &loaded.read(), previous));
    Remote::new(data, Callback::new(move |()| loader.retry()))
}

/// The outcome of the last load, and the path it was for.
struct Loaded<T> {
    path: Option<String>,
    value: Value<T>,
}

enum Value<T> {
    Loading,
    Error { message: String, retrying: bool },
    Ready(Response<T>),
}

impl<T: Send + Sync + 'static> Loaded<T> {
    /// What there is of `path` before anything is fetched: its cached response, or nothing.
    fn at(path: Option<String>) -> Self {
        let cached = path.as_deref().and_then(read_cache);
        Self {
            value: cached.map_or(Value::Loading, Value::Ready),
            path,
        }
    }
}

impl<T> From<&Value<T>> for RemoteData<T> {
    fn from(value: &Value<T>) -> Self {
        match value {
            Value::Loading => Self::Loading,
            Value::Error { message, retrying } => Self::Error {
                message: message.clone(),
                retrying: *retrying,
            },
            Value::Ready(response) => Self::Ready(Arc::clone(&response.data)),
        }
    }
}

/// What the page at `path` shows, given what was loaded last.
fn shown<T: Send + Sync + 'static>(
    path: Option<&str>,
    loaded: &Loaded<T>,
    previous: PreviousPath,
) -> RemoteData<T> {
    let Some(path) = path else {
        return RemoteData::Loading;
    };
    let current = loaded.path.as_deref();
    if current == Some(path) {
        return (&loaded.value).into();
    }
    if let Some(cached) = read_cache(path) {
        return RemoteData::Ready(cached.data);
    }
    // Another path's data lingers while this one loads (e.g. a new filter); data for another
    // account is never shown under this one.
    let same_account = current.and_then(account_of) == account_of(path);
    if previous == PreviousPath::Keep && same_account {
        (&loaded.value).into()
    } else {
        RemoteData::Loading
    }
}

/// The account a scoped API path asks about, or `None` for unscoped paths.
fn account_of(path: &str) -> Option<String> {
    let (_, query) = path.split_once('?')?;
    let mut parameters = form_urlencoded::parse(query.as_bytes());
    let (_, account) = parameters.find(|(name, _)| name == SCOPE_PARAM)?;
    Some(account.into_owned())
}

/// Fetches one `use_remote_data`'s path.
struct Loader<T: Send + Sync + 'static> {
    loaded: RwSignal<Loaded<T>>,
    schedule: StoredValue<Schedule>,
    /// Notified when it is time to try again.
    attempt: RwSignal<()>,
    /// Which stale load in the banner is this one's.
    stale_key: Id,
    /// Refetches at once without blanking what is on screen (the stale banner's Retry).
    refresh: Callback<()>,
}

impl<T: Send + Sync + 'static> Clone for Loader<T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: Send + Sync + 'static> Copy for Loader<T> {}

impl<T: DeserializeOwned + Send + Sync + 'static> Loader<T> {
    /// The body of the effect: whatever the run before it started is cancelled by now.
    fn sync(self, path: Option<String>, revision: u64, visible: bool) {
        let Some(path) = path else {
            self.schedule.update_value(Schedule::stop);
            clear_stale(self.stale_key);
            return;
        };
        if !self.schedule.with_value(|schedule| schedule.is_at(&path)) {
            clear_stale(self.stale_key);
        }
        let delay = self
            .schedule
            .try_update_value(|schedule| schedule.next(&path, revision, visible));
        let Some(delay) = delay.flatten() else {
            return;
        };
        let abort = Abort::new();
        let signal = abort.signal();
        abort.until_cleanup();
        let retry = StoredValue::new_local(None);
        timeout(delay, move || {
            spawn_local(async move {
                let result = get_json(&path, signal.as_ref()).await;
                // Another path, a newer revision or an unmount came in between.
                if signal.is_none_or(|signal| signal.aborted()) {
                    return;
                }
                match result {
                    Ok(data) => self.succeed(path, revision, data),
                    Err(error) => self.fail(path, &error, retry),
                }
            });
        })
        .until_cleanup();
    }

    fn succeed(self, path: String, revision: u64, data: T) {
        let response = Response {
            data: Arc::new(data),
            at: now_ms(),
        };
        self.schedule
            .update_value(|schedule| schedule.succeeded(revision));
        write_cache(&path, response.clone());
        clear_stale(self.stale_key);
        self.loaded.set(Loaded {
            path: Some(path),
            value: Value::Ready(response),
        });
    }

    fn fail(
        self,
        path: String,
        error: &RequestError,
        retry: StoredValue<Option<Timer>, LocalStorage>,
    ) {
        // A dropped connection or a restarting server is transient: keep what is on screen and
        // try again, instead of swapping a good table for an error until the next push.
        if error.is_transient() {
            let wait = self.schedule.try_update_value(Schedule::failed).flatten();
            retry.set_value(wait.map(|wait| timeout(wait, move || self.attempt.notify())));
        }
        // Keep this path's last good response, or its cached copy when revisiting a page, and
        // report it as stale so the page says how old it is instead of failing silently.
        let on_screen = self.loaded.with_untracked(|loaded| match &loaded.value {
            Value::Ready(response) if loaded.path.as_deref() == Some(&path) => Some(response.at),
            _ => None,
        });
        let last_success = on_screen.or_else(|| {
            let cached = read_cache(&path)?;
            let at = cached.at;
            self.loaded.set(Loaded {
                path: Some(path.clone()),
                value: Value::Ready(cached),
            });
            Some(at)
        });
        let message = error.to_string();
        match last_success {
            Some(at) => mark_stale(StaleLoad::new(self.stale_key, message, at, self.refresh)),
            None => self.loaded.set(Loaded {
                path: Some(path),
                value: Value::Error {
                    message,
                    retrying: false,
                },
            }),
        }
    }

    /// The page's own Retry: a failed page keeps its error (and the focused button) mounted
    /// while the retry runs.
    fn retry(self) {
        self.loaded.update(|loaded| match &mut loaded.value {
            Value::Error { retrying, .. } => *retrying = true,
            Value::Loading | Value::Ready(_) => loaded.value = Value::Loading,
        });
        self.refresh.run(());
    }
}

#[cfg(test)]
mod tests {
    use super::account_of;

    #[test]
    fn a_path_belongs_to_the_account_in_its_query() {
        assert_eq!(account_of("/api/items?a=1&account=7").as_deref(), Some("7"));
        assert_eq!(account_of("/api/items?account=all").as_deref(), Some("all"));
        assert_eq!(account_of("/api/items?accounts=7"), None);
        assert_eq!(account_of("/api/watchlist"), None);
    }
}

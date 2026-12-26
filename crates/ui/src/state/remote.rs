use super::app_state::{AppState, StaleLoad};
use super::cache::Response;
use super::schedule::Schedule;
use crate::platform::{Request, RequestError, decode, host};
use gpui::{Context, Entity, SharedString, Task};
use oi_core::storage::config::remote_data::SCOPE_PARAM;
use serde::de::DeserializeOwned;
use std::rc::Rc;
use url::form_urlencoded;

/// What a page has of the data it asked for.
#[derive(Debug)]
pub enum RemoteData<T> {
    Loading,
    Error {
        /// Why, as the server or the connection put it.
        message: SharedString,
        /// The user pressed Retry and the answer is not in yet.
        retrying: bool,
    },
    Ready(Rc<T>),
}

/// The outcome of the last load, and the path it was for.
struct Loaded<T> {
    path: Option<String>,
    value: Value<T>,
}

enum Value<T> {
    Loading,
    Error {
        message: SharedString,
        retrying: bool,
    },
    Ready(Response<T>),
}

impl<T> From<&Value<T>> for RemoteData<T> {
    fn from(value: &Value<T>) -> Self {
        match value {
            Value::Loading => Self::Loading,
            Value::Error { message, retrying } => Self::Error {
                message: message.clone(),
                retrying: *retrying,
            },
            Value::Ready(response) => Self::Ready(Rc::clone(&response.data)),
        }
    }
}

/// What decides when to fetch.
#[derive(Clone, Default, PartialEq, Eq)]
struct Inputs {
    path: Option<String>,
    revision: u64,
    visible: bool,
}

/// A page's data: fetched, cached, refetched when the server says it changed, and never blanked
/// while a newer copy is on its way.
///
/// The page calls [`Self::sync`] whenever something it asks by may have changed. A new path (user
/// action) and the first load fetch at once; a new revision alone refetches debounced, and waits
/// while the window is hidden (one catch-up fetch runs when it returns).
pub struct Remote<T> {
    app: Entity<AppState>,
    inputs: Option<Inputs>,
    loaded: Loaded<T>,
    /// Whether the data of another path of the same account stays while this one loads.
    keeps_previous: bool,
    schedule: Schedule,
    /// The fetch under way, or waiting for its moment. Replacing it cancels it.
    fetch: Option<Task<()>>,
    retry: Option<Task<()>>,
}

impl<T: DeserializeOwned + Send + 'static> Remote<T> {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        // Data that goes away no longer has anything stale to report.
        let key = cx.entity_id();
        cx.on_release(move |this, cx| {
            this.app.update(cx, |app, cx| app.clear_stale(key, cx));
        })
        .detach();
        Self {
            app,
            inputs: None,
            loaded: Loaded {
                path: None,
                value: Value::Loading,
            },
            keeps_previous: true,
            schedule: Schedule::default(),
            fetch: None,
            retry: None,
        }
    }

    /// Shows nothing of another path while this one loads, not even for the same account. For data
    /// that can be acted on, which must be what was asked for.
    pub fn without_previous(mut self) -> Self {
        self.keeps_previous = false;
        self
    }

    /// GETs `path` when it is time to. Without a path nothing is fetched.
    pub fn sync(&mut self, path: Option<String>, revision: u64, cx: &mut Context<Self>) {
        let inputs = Inputs {
            path,
            revision,
            visible: self.app.read(cx).is_visible(),
        };
        if self.inputs.as_ref() != Some(&inputs) {
            self.inputs = Some(inputs);
            self.load(cx);
            cx.notify();
        }
    }

    /// What to show now. Cached data shows at once; data for the same account stays while another
    /// path loads (e.g. a new filter), but another account's data never does.
    pub fn data(&self, cx: &gpui::App) -> RemoteData<T> {
        let path = self
            .inputs
            .as_ref()
            .and_then(|inputs| inputs.path.as_deref());
        let Some(path) = path else {
            return RemoteData::Loading;
        };
        let current = self.loaded.path.as_deref();
        if current == Some(path) {
            return (&self.loaded.value).into();
        }
        if let Some(cached) = self.app.read(cx).cache.read(path) {
            return RemoteData::Ready(cached.data);
        }
        if self.keeps_previous && current.and_then(account_of) == account_of(path) {
            (&self.loaded.value).into()
        } else {
            RemoteData::Loading
        }
    }

    /// Fetches if the schedule says so. Whatever was under way is cancelled.
    fn load(&mut self, cx: &mut Context<Self>) {
        self.fetch = None;
        self.retry = None;
        let Some(inputs) = self.inputs.clone() else {
            return;
        };
        let key = cx.entity_id();
        let Some(path) = inputs.path else {
            self.schedule.stop();
            self.app.update(cx, |app, cx| app.clear_stale(key, cx));
            return;
        };
        if !self.schedule.is_at(&path) {
            self.app.update(cx, |app, cx| app.clear_stale(key, cx));
        }
        let revision = inputs.revision;
        let Some(delay) = self.schedule.next(&path, revision, inputs.visible) else {
            return;
        };
        let timer = (!delay.is_zero()).then(|| cx.background_executor().timer(delay));
        let host = host(cx);
        self.fetch = Some(cx.spawn(async move |this, cx| {
            if let Some(timer) = timer {
                timer.await;
            }
            let request = Request {
                path: path.clone(),
                body: None,
            };
            let answer = match host.request(request).await {
                // The items of a large account are megabytes. Reading them here would hold up the
                // window, and they arrive again after every change.
                Ok(body) => {
                    let reading = async move { decode::<T>(&body) };
                    cx.background_executor().spawn(reading).await
                }
                Err(error) => Err(error),
            };
            // The page may be gone by now.
            let _ = this.update(cx, |this, cx| {
                match answer {
                    Ok(data) => this.succeed(path, revision, data, cx),
                    Err(error) => this.fail(path, &error, cx),
                }
                cx.notify();
            });
        }));
    }

    fn succeed(&mut self, path: String, revision: u64, data: T, cx: &mut Context<Self>) {
        let response = Response {
            data: Rc::new(data),
            at: host(cx).now_ms(),
        };
        self.schedule.succeeded(revision);
        let key = cx.entity_id();
        self.app.update(cx, |app, cx| {
            app.cache.write(&path, response.clone());
            app.clear_stale(key, cx);
        });
        self.loaded = Loaded {
            path: Some(path),
            value: Value::Ready(response),
        };
    }

    fn fail(&mut self, path: String, error: &RequestError, cx: &mut Context<Self>) {
        // A dropped connection or a restarting server is transient: keep what is on screen and
        // try again, instead of swapping a good table for an error until the next push.
        if error.is_transient()
            && let Some(wait) = self.schedule.failed()
        {
            let timer = cx.background_executor().timer(wait);
            self.retry = Some(cx.spawn(async move |this, cx| {
                timer.await;
                // The page may be gone by now.
                let _ = this.update(cx, |this, cx| this.load(cx));
            }));
        }
        // Keep this path's last good response, or its cached copy when revisiting a page, and
        // report it as stale so the page says how old it is instead of failing silently.
        let on_screen = match &self.loaded.value {
            Value::Ready(response) if self.loaded.path.as_ref() == Some(&path) => {
                Some(response.clone())
            }
            _ => self.app.read(cx).cache.read(&path),
        };
        let value = match on_screen {
            Some(response) => {
                let load = self.stale_load(response.at, cx);
                self.app.update(cx, |app, cx| app.mark_stale(load, cx));
                Value::Ready(response)
            }
            None => Value::Error {
                message: error.to_string().into(),
                retrying: false,
            },
        };
        self.loaded = Loaded {
            path: Some(path),
            value,
        };
    }

    fn stale_load(&self, last_success_at: i64, cx: &Context<Self>) -> StaleLoad {
        let this = cx.weak_entity();
        StaleLoad {
            key: cx.entity_id(),
            last_success_at,
            refresh: Rc::new(move |cx| {
                // The page may be gone by now.
                let _ = this.update(cx, Self::reload);
            }),
        }
    }

    /// Fetches again at once without blanking what is on screen.
    fn reload(&mut self, cx: &mut Context<Self>) {
        self.schedule.retry_now();
        self.load(cx);
    }

    /// The page's own Retry: a failed page keeps its error on screen while the retry runs.
    pub fn retry(&mut self, cx: &mut Context<Self>) {
        if let Value::Error { retrying, .. } = &mut self.loaded.value {
            *retrying = true;
        }
        self.reload(cx);
        cx.notify();
    }
}

/// The account a scoped API path asks about, or `None` for unscoped paths.
fn account_of(path: &str) -> Option<String> {
    let (_, query) = path.split_once('?')?;
    let mut parameters = form_urlencoded::parse(query.as_bytes());
    let (_, account) = parameters.find(|(name, _)| name == SCOPE_PARAM)?;
    Some(account.into_owned())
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

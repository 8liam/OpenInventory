//! What the interface needs from outside itself: the server, the clock, stored choices and files.
//! It sits behind one trait, so the tests can hold the clock still and answer for the server.

mod client;
mod event_text;
mod instance;
mod links;
mod native;
mod picture;
mod picture_cache;
mod picture_file;
mod server;
mod stored;
mod supervisor;

pub(crate) use instance::{Claim, Instance, claim};
pub use native::NativeHost;
pub use picture::{Picture, PictureError, PictureSource};
pub use picture_cache::{PictureCache, use_picture};
pub(crate) use server::settings_file;
pub use server::{RunningServer, StartError};
pub(crate) use stored::StoredSettings;

use futures::channel::mpsc::UnboundedReceiver;
use futures::stream::Stream;
use gpui::{App, Global, RenderImage};
use oi_core::storage::config::remote_data::SERVER_ERROR_STATUS;
use oi_core::storage::types::ApiError;
use oi_core::utils::format::{format_date, format_date_time, format_timestamp};
use serde::de::DeserializeOwned;
use std::any::Any;
use std::pin::Pin;
use std::rc::Rc;
use std::sync::Arc;
use std::task::{Context, Poll};

/// Work the interface waits for. It stays on the main thread, like the interface.
pub type LocalFuture<T> = Pin<Box<dyn Future<Output = T>>>;

/// Why a request came to nothing. Its text is what the user sees.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RequestError {
    /// No answer: the server is down or the connection dropped.
    #[error("{0}")]
    Unreachable(String),
    /// The server answered with an error.
    #[error("{message}")]
    Refused { status: u16, message: String },
    /// The answer is not the JSON this app expects.
    #[error("{0}")]
    Unreadable(String),
}

impl RequestError {
    /// A failure worth retrying (the connection or the server), as opposed to a request the
    /// server rejected.
    pub fn is_transient(&self) -> bool {
        match self {
            Self::Unreachable(_) => true,
            Self::Refused { status, .. } => *status >= SERVER_ERROR_STATUS,
            Self::Unreadable(_) => false,
        }
    }

    /// From an answer whose status is not a success.
    pub fn refused(status: u16, body: &str) -> Self {
        let message = serde_json::from_str::<ApiError>(body)
            .map_or_else(|_| format!("Request failed ({status})"), |body| body.error);
        Self::Refused { status, message }
    }
}

/// One call of the server's HTTP API.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Request {
    /// The path and its query, from the server's root.
    pub path: String,
    /// JSON to POST; a GET without it.
    pub body: Option<String>,
}

/// What comes in over the live connection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StreamEvent {
    Message(String),
    /// The connection is gone, and nothing opens it again by itself.
    Dropped,
}

/// An open event stream. Dropping it closes the connection.
pub struct EventFeed {
    events: UnboundedReceiver<StreamEvent>,
    _connection: Box<dyn Any>,
}

impl EventFeed {
    pub fn new(events: UnboundedReceiver<StreamEvent>, connection: impl Any) -> Self {
        Self {
            events,
            _connection: Box::new(connection),
        }
    }
}

impl Stream for EventFeed {
    type Item = StreamEvent;

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<StreamEvent>> {
        Pin::new(&mut self.events).poll_next(cx)
    }
}

/// A file the user asked to keep.
pub struct Download {
    pub name: String,
    pub content: String,
}

pub trait Host {
    fn now_ms(&self) -> i64;
    /// Minutes east of UTC in the user's zone at that moment.
    fn utc_offset_minutes(&self, timestamp_ms: i64) -> i32;
    /// When the year the moment falls in began, in the user's zone.
    fn year_start(&self, timestamp_ms: i64) -> i64;
    fn read_stored(&self, key: &str) -> Option<String>;
    fn write_stored(&self, key: &str, value: &str);
    fn remove_stored(&self, key: &str);
    /// The body of a successful answer.
    fn request(&self, request: Request) -> LocalFuture<Result<String, RequestError>>;
    fn events(&self, path: &str) -> EventFeed;
    fn picture(&self, source: PictureSource)
    -> LocalFuture<Result<Arc<RenderImage>, PictureError>>;
    fn save(&self, download: Download, cx: &mut App);
    /// Gives a link to the system. Call [`open_link`], which checks it first.
    fn open_link(&self, link: &str, cx: &mut App);
}

struct CurrentHost(Rc<dyn Host>);

impl Global for CurrentHost {}

/// Chooses the host. Everything below asks [`host`] for it, so tests bring their own.
pub fn set_host(host: Rc<dyn Host>, cx: &mut App) {
    cx.set_global(CurrentHost(host));
}

/// The day a moment falls on in the user's zone, for labels.
pub fn local_date(timestamp_ms: i64, cx: &App) -> String {
    format_date(timestamp_ms, host(cx).utc_offset_minutes(timestamp_ms))
}

/// [`local_date`] with the time of day.
pub fn local_date_time(timestamp_ms: i64, cx: &App) -> String {
    format_date_time(timestamp_ms, host(cx).utc_offset_minutes(timestamp_ms))
}

/// Opens a link outside the app: a web page in the browser, or an item in the game.
pub fn open_link(link: &str, cx: &mut App) {
    if links::may_open(link) {
        host(cx).open_link(link, cx);
    } else {
        tracing::warn!("a link that is neither a web page nor an item was not opened");
    }
}

/// The moment to the second, in figures.
pub fn local_timestamp(timestamp_ms: i64, cx: &App) -> String {
    format_timestamp(timestamp_ms, host(cx).utc_offset_minutes(timestamp_ms))
}

pub fn host(cx: &App) -> Rc<dyn Host> {
    Rc::clone(&cx.global::<CurrentHost>().0)
}

/// Reads an answer as JSON.
pub fn decode<T: DeserializeOwned>(body: &str) -> Result<T, RequestError> {
    serde_json::from_str(body).map_err(|cause| RequestError::Unreadable(cause.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_shows_the_servers_own_words_or_its_status() {
        let refused = RequestError::refused(503, r#"{"error":"Steam is down"}"#);
        assert_eq!(refused.to_string(), "Steam is down");
        assert!(refused.is_transient());
        let plain = RequestError::refused(404, "<html>");
        assert_eq!(plain.to_string(), "Request failed (404)");
        assert!(!plain.is_transient());
    }
}

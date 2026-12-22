//! The live snapshot, pushed by the server over an `EventSource`. The stream is open while
//! anything on the page reads it, and there is one however many do.

use super::remote_data::clear_cache;
use super::stale_data::set_stream_state;
use crate::dom::{Timer, now_ms, timeout};
use leptos::prelude::*;
use oi_core::storage::config::{STREAM_RECONNECT_DELAYS, storage_api};
use oi_core::storage::types::{AppSnapshot, AuthState, SnapshotConnection};
use std::cell::RefCell;
use std::sync::LazyLock;
use wasm_bindgen::JsCast;
use wasm_bindgen::closure::Closure;
use web_sys::{EventSource, MessageEvent};

const NO_ACCOUNTS: AppSnapshot = AppSnapshot {
    accounts: Vec::new(),
    login: AuthState::SignedOut,
    last_login: None,
    revision: 0,
};

static SNAPSHOT: LazyLock<ArcRwSignal<AppSnapshot>> =
    LazyLock::new(|| ArcRwSignal::new(NO_ACCOUNTS));
/// False until the server's first push; before that "signed out" is a guess, not a fact.
static RECEIVED: LazyLock<ArcRwSignal<bool>> = LazyLock::new(|| ArcRwSignal::new(false));
static CONNECTION: LazyLock<ArcRwSignal<SnapshotConnection>> =
    LazyLock::new(|| ArcRwSignal::new(SnapshotConnection::Connecting));

/// The parts of the stream nothing on screen depends on.
#[derive(Default)]
struct Stream {
    readers: usize,
    source: Option<Source>,
    reconnect: Option<Timer>,
    attempts: usize,
    /// When the last snapshot arrived, so a dropped stream can say how old the screen is.
    last_snapshot_at: Option<i64>,
}

thread_local! {
    static STREAM: RefCell<Stream> = RefCell::default();
}

/// No signal may be written inside `change`: its readers may come back here.
fn with_stream<U>(change: impl FnOnce(&mut Stream) -> U) -> U {
    STREAM.with_borrow_mut(change)
}

/// An open `EventSource`, closed when dropped.
struct Source {
    source: EventSource,
    _on_message: Closure<dyn Fn(MessageEvent)>,
    _on_error: Closure<dyn Fn()>,
}

impl Source {
    fn open() -> Option<Self> {
        // Refused only for an address that is not a URL.
        let source = EventSource::new(storage_api::EVENTS).ok()?;
        let on_message = Closure::<dyn Fn(MessageEvent)>::new(|event: MessageEvent| {
            receive(&event.data().as_string().unwrap_or_default());
        });
        let failing = source.clone();
        let on_error = Closure::<dyn Fn()>::new(move || {
            fail(failing.ready_state() == EventSource::CLOSED);
        });
        source.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        source.set_onerror(Some(on_error.as_ref().unchecked_ref()));
        Some(Self {
            source,
            _on_message: on_message,
            _on_error: on_error,
        })
    }
}

impl Drop for Source {
    fn drop(&mut self) {
        self.source.set_onmessage(None);
        self.source.set_onerror(None);
        self.source.close();
    }
}

fn set_connection(next: SnapshotConnection) {
    if CONNECTION.get_untracked() == next {
        return;
    }
    CONNECTION.set(next);
    set_stream_state(
        next == SnapshotConnection::Reconnecting,
        with_stream(|stream| stream.last_snapshot_at),
    );
}

fn receive(message: &str) {
    let Ok(snapshot) = serde_json::from_str::<AppSnapshot>(message) else {
        // A server from another version speaks a shape this page can't read; say so instead of
        // waiting forever.
        if !RECEIVED.get_untracked() {
            set_connection(SnapshotConnection::Incompatible);
        }
        return;
    };
    let now = Some(now_ms());
    with_stream(|stream| {
        stream.last_snapshot_at = now;
        stream.attempts = 0;
        stream.reconnect = None;
    });
    if snapshot.accounts.is_empty() {
        clear_cache();
    }
    RECEIVED.maybe_update(|received| !std::mem::replace(received, true));
    CONNECTION.maybe_update(|connection| {
        std::mem::replace(connection, SnapshotConnection::Open) != SnapshotConnection::Open
    });
    set_stream_state(false, now);
    SNAPSHOT.maybe_update(|current| {
        let differs = *current != snapshot;
        *current = snapshot;
        differs
    });
}

fn fail(closed: bool) {
    // Before any data, the first-load screen reports the failure and offers Retry.
    if !RECEIVED.get_untracked() {
        set_connection(SnapshotConnection::Disconnected);
        return;
    }
    // After that the last snapshot stays on screen under a "reconnecting" banner. EventSource
    // retries a dropped stream itself but gives up for good on a bad response (e.g. a proxy
    // 502), so a closed stream is re-opened here.
    set_connection(SnapshotConnection::Reconnecting);
    if closed {
        with_stream(Stream::schedule_reconnect);
    }
}

impl Stream {
    /// Re-opens a stream the browser gave up on, waiting longer after each failed attempt.
    fn schedule_reconnect(&mut self) {
        let last = STREAM_RECONNECT_DELAYS.len() - 1;
        let wait = STREAM_RECONNECT_DELAYS[self.attempts.min(last)];
        self.attempts += 1;
        self.reconnect = Some(timeout(wait, || {
            with_stream(|stream| stream.source = Source::open());
        }));
    }

    fn close(&mut self) {
        self.reconnect = None;
        self.source = None;
    }
}

/// Keeps the stream open until the current owner is cleaned up.
fn read_stream() {
    with_stream(|stream| {
        stream.readers += 1;
        if stream.source.is_none() {
            stream.source = Source::open();
        }
    });
    on_cleanup(|| {
        with_stream(|stream| {
            stream.readers -= 1;
            if stream.readers == 0 {
                stream.close();
            }
        });
    });
}

/// Whether the server has told us the real auth state yet.
pub fn use_snapshot_received() -> Signal<bool> {
    read_stream();
    RECEIVED.clone().into()
}

/// How the live connection to the server is doing, for the first-load screen.
pub fn use_snapshot_connection() -> Signal<SnapshotConnection> {
    read_stream();
    CONNECTION.clone().into()
}

/// Every account and the add-account login in progress. It changes with every push, so follow
/// one part of it through a `Memo`.
pub fn use_app_snapshot() -> Signal<AppSnapshot> {
    read_stream();
    SNAPSHOT.clone().into()
}

/// Drops the current event stream and opens a new one (a closed `EventSource` never reconnects
/// by itself).
pub fn retry_snapshot_connection() {
    with_stream(|stream| {
        stream.close();
        stream.attempts = 0;
    });
    set_connection(if RECEIVED.get_untracked() {
        SnapshotConnection::Reconnecting
    } else {
        SnapshotConnection::Connecting
    });
    with_stream(|stream| {
        if stream.readers > 0 {
            stream.source = Source::open();
        }
    });
}

pub(super) fn forget() {
    with_stream(|stream| {
        // A reader that has just left the page may still have to say so.
        let readers = stream.readers;
        *stream = Stream {
            readers,
            ..Stream::default()
        };
    });
    SNAPSHOT.set(NO_ACCOUNTS);
    RECEIVED.set(false);
    CONNECTION.set(SnapshotConnection::Connecting);
}

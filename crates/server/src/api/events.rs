//! The event stream pages follow the server's state through.

use std::convert::Infallible;
use std::sync::Arc;

use axum::body::Body;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use bytes::Bytes;
use futures_util::stream;
use oi_core::storage::config::SSE_KEEP_ALIVE;
use oi_steam::accounts::AccountManager;
use tokio::sync::watch;
use tokio::time::{Instant, Interval, MissedTickBehavior, interval_at};

use super::app::App;
use super::connections::closed;
use crate::config::SSE_HEADERS;

const KEEP_ALIVE_FRAME: Bytes = Bytes::from_static(b": keep-alive\n\n");

/// One page listening. A frame is only made once the page has taken the one before it, and it
/// holds the state as it is then. A page that stops reading so misses states but costs no memory.
struct Listener {
    accounts: Arc<AccountManager>,
    changes: watch::Receiver<u64>,
    /// The revision of the last snapshot sent.
    sent: Option<u64>,
    keep_alive: Interval,
    closing: watch::Receiver<bool>,
}

pub(super) fn stream(app: &App) -> Response {
    let mut changes = app.accounts.subscribe();
    // The first frame is the state as it is.
    changes.mark_changed();
    let mut keep_alive = interval_at(Instant::now() + SSE_KEEP_ALIVE, SSE_KEEP_ALIVE);
    keep_alive.set_missed_tick_behavior(MissedTickBehavior::Skip);
    let listener = Listener {
        accounts: Arc::clone(&app.accounts),
        changes,
        sent: None,
        keep_alive,
        closing: app.closing.subscribe(),
    };
    let frames = stream::unfold(listener, |mut listener| async {
        let frame = listener.next_frame().await?;
        Some((Ok::<_, Infallible>(frame), listener))
    });
    (StatusCode::OK, SSE_HEADERS, Body::from_stream(frames)).into_response()
}

impl Listener {
    /// The next frame, or `None` when the stream ends.
    async fn next_frame(&mut self) -> Option<Bytes> {
        loop {
            tokio::select! {
                biased;
                () = closed(&mut self.closing) => return None,
                changed = self.changes.changed() => {
                    changed.ok()?;
                    if let Some(frame) = self.snapshot_frame() {
                        return Some(frame);
                    }
                }
                _ = self.keep_alive.tick() => return Some(KEEP_ALIVE_FRAME),
            }
        }
    }

    /// The state, unless it has been sent already: reading it can itself be what notices a
    /// change, and then wakes this once more.
    fn snapshot_frame(&mut self) -> Option<Bytes> {
        let snapshot = self.accounts.snapshot();
        if self.sent == Some(snapshot.revision) {
            return None;
        }
        let json = serde_json::to_string(&snapshot)
            .inspect_err(|error| tracing::error!(%error, "a snapshot could not be written"))
            .ok()?;
        self.sent = Some(snapshot.revision);
        Some(format!("data: {json}\n\n").into())
    }
}

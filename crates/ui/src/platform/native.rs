//! The app's own [`Host`]: the server in this process, the system's clock and its files.

use super::client::Client;
use super::picture_file;
use super::server::RunningServer;
use super::stored::StoredSettings;
use super::{
    Download, EventFeed, Host, LocalFuture, PictureError, PictureSource, Request, RequestError,
    StreamEvent,
};
use futures::channel::mpsc;
use gpui::{App, RenderImage};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use oi_server::http::Fetch;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

pub struct NativeHost {
    client: Client,
    http: Arc<dyn Fetch>,
    runtime: Handle,
    stored: StoredSettings,
}

/// Stops a task when the interface no longer wants what it makes.
struct AbortOnDrop(JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

impl NativeHost {
    pub fn shared(server: &RunningServer) -> Rc<dyn Host> {
        Rc::new(Self {
            client: server.client.clone(),
            http: Arc::clone(&server.http),
            runtime: server.handle(),
            stored: StoredSettings::open(server.settings_file.clone()),
        })
    }

    /// Runs `work` where the sockets are and waits for it here.
    fn run<T: Send + 'static, E: Send + 'static>(
        &self,
        work: impl Future<Output = Result<T, E>> + Send + 'static,
        stopped: impl FnOnce(String) -> E + 'static,
    ) -> LocalFuture<Result<T, E>> {
        let task = self.runtime.spawn(work);
        Box::pin(async move {
            task.await
                .unwrap_or_else(|error| Err(stopped(error.to_string())))
        })
    }
}

fn in_local_zone(timestamp_ms: i64) -> Option<jiff::ZonedDateTime> {
    let timestamp = Timestamp::from_millisecond(timestamp_ms).ok()?;
    Some(timestamp.to_zoned_datetime(TimeZone::system()))
}

impl Host for NativeHost {
    fn now_ms(&self) -> i64 {
        let since = SystemTime::now().duration_since(UNIX_EPOCH);
        since.map_or(0, |since| {
            i64::try_from(since.as_millis()).unwrap_or(i64::MAX)
        })
    }

    fn utc_offset_minutes(&self, timestamp_ms: i64) -> i32 {
        in_local_zone(timestamp_ms).map_or(0, |zoned| zoned.offset().seconds() / 60)
    }

    fn year_start(&self, timestamp_ms: i64) -> i64 {
        in_local_zone(timestamp_ms)
            .and_then(|zoned| zoned.first_of_year().ok()?.start_of_day().ok())
            .map_or(timestamp_ms, |start| start.timestamp().as_millisecond())
    }

    fn read_stored(&self, key: &str) -> Option<String> {
        self.stored.read(key)
    }

    fn write_stored(&self, key: &str, value: &str) {
        self.stored.write(key, value);
    }

    fn remove_stored(&self, key: &str) {
        self.stored.remove(key);
    }

    fn request(&self, request: Request) -> LocalFuture<Result<String, RequestError>> {
        let client = self.client.clone();
        self.run(
            async move { client.text(request).await },
            RequestError::Unreachable,
        )
    }

    fn events(&self, path: &str) -> EventFeed {
        let (sender, events) = mpsc::unbounded();
        let (client, path) = (self.client.clone(), path.to_owned());
        let reading = self.runtime.spawn(async move {
            // A send fails only once the feed is gone, and this task with it.
            let messages = sender.clone();
            let read = client.follow(path, move |text| {
                let _ = messages.unbounded_send(StreamEvent::Message(text));
            });
            if let Err(error) = read.await {
                tracing::debug!(%error, "the event stream ended");
            }
            let _ = sender.unbounded_send(StreamEvent::Dropped);
        });
        EventFeed::new(events, AbortOnDrop(reading))
    }

    fn picture(
        &self,
        source: PictureSource,
    ) -> LocalFuture<Result<Arc<RenderImage>, PictureError>> {
        let http = Arc::clone(&self.http);
        self.run(
            async move {
                let picture = picture_file::load(http.as_ref(), &source.url).await?;
                Ok(source.render(&picture))
            },
            PictureError::new,
        )
    }

    fn save(&self, download: Download, cx: &mut App) {
        let folder = std::env::home_dir().unwrap_or_default();
        let chosen = cx.prompt_for_new_path(&folder, Some(&download.name));
        cx.spawn(async move |_| {
            // Cancelled, or the window is gone.
            let Ok(Ok(Some(path))) = chosen.await else {
                return;
            };
            if let Err(error) = std::fs::write(&path, download.content) {
                tracing::error!(%error, "could not save {}", path.display());
            }
        })
        .detach();
    }

    fn open_link(&self, link: &str, cx: &mut App) {
        cx.open_url(link);
    }
}

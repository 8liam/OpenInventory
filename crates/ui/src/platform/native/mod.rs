//! The desktop: the server runs in this process, and the interface talks to it over loopback.

mod client;
mod event_text;
mod server;
mod stored;

pub use server::{RunningServer, StartError};

use super::{
    Download, EventFeed, Host, LocalFuture, PictureError, PictureSource, Request, RequestError,
    StreamEvent,
};
use client::Client;
use futures::channel::mpsc;
use gpui::{App, RenderImage};
use image::imageops::{FilterType, overlay};
use image::{DynamicImage, RgbaImage};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use std::net::SocketAddr;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use stored::StoredSettings;
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

pub struct NativeHost {
    client: Client,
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
    /// `settings_file` keeps what the browser keeps in `localStorage`.
    pub fn shared(server: SocketAddr, runtime: Handle, settings_file: PathBuf) -> Rc<dyn Host> {
        Rc::new(Self {
            client: Client::new(server),
            runtime,
            stored: StoredSettings::open(settings_file),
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

    /// GPUI does not report the system's choice yet.
    fn prefers_reduced_motion(&self) -> bool {
        false
    }

    fn read_stored(&self, key: &str) -> Option<String> {
        self.stored.read(key)
    }

    fn write_stored(&self, key: &str, value: &str) {
        self.stored.write(key, value);
    }

    fn request(&self, request: Request) -> LocalFuture<Result<String, RequestError>> {
        let client = self.client;
        self.run(
            async move { client.text(request).await },
            RequestError::Unreachable,
        )
    }

    fn events(&self, path: &str) -> EventFeed {
        let (sender, events) = mpsc::unbounded();
        let (client, path) = (self.client, path.to_owned());
        let reading = self.runtime.spawn(async move {
            // A send fails only once the feed is gone, and this task with it.
            let messages = sender.clone();
            let read = client.follow(path, move |text| {
                let _ = messages.unbounded_send(StreamEvent::Message(text));
            });
            if let Err(error) = read.await {
                tracing::debug!(%error, "the event stream ended");
            }
            let _ = sender.unbounded_send(StreamEvent::Dropped { closed: true });
        });
        EventFeed::new(events, AbortOnDrop(reading))
    }

    fn picture(
        &self,
        source: PictureSource,
    ) -> LocalFuture<Result<Arc<RenderImage>, PictureError>> {
        let client = self.client;
        self.run(
            async move {
                let request = Request {
                    path: source.path(),
                    body: None,
                };
                let bytes = client.bytes(request).await.map_err(PictureError::new)?;
                let decoded = image::load_from_memory(&bytes).map_err(PictureError::new)?;
                source.render(scaled(&source, &decoded).into_raw())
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

    /// The server is part of this app, so it always matches.
    fn reload(&self) {}
}

fn scaled(source: &PictureSource, picture: &DynamicImage) -> RgbaImage {
    let place = source.fit(picture.width(), picture.height());
    let small = picture.resize_exact(place.width, place.height, FilterType::Triangle);
    let mut square = RgbaImage::new(source.side, source.side);
    overlay(
        &mut square,
        &small.to_rgba8(),
        place.x.into(),
        place.y.into(),
    );
    square
}

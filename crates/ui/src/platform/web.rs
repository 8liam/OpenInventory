//! The browser: `fetch`, `EventSource`, `localStorage`, and a 2D canvas that decodes pictures.

mod dom;
mod events;
mod graphics;
mod pictures;

use super::{
    Download, EventFeed, Host, LocalFuture, PictureError, PictureSource, Request, RequestError,
};
use dom::{describe, window};
use gpui::{App, RenderImage};
use js_sys::Date;
use std::rc::Rc;
use std::sync::Arc;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{Headers, RequestInit, Response};

pub use dom::fetch_bytes;
pub use graphics::reload_when_lost;

pub struct WebHost;

impl WebHost {
    pub fn shared() -> Rc<dyn Host> {
        Rc::new(Self)
    }
}

#[expect(clippy::cast_precision_loss, reason = "timestamps are far below 2^53")]
fn date(timestamp_ms: i64) -> Date {
    Date::new(&JsValue::from_f64(timestamp_ms as f64))
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "a date's milliseconds and an offset's minutes are whole"
)]
impl Host for WebHost {
    fn now_ms(&self) -> i64 {
        Date::now() as i64
    }

    fn utc_offset_minutes(&self, timestamp_ms: i64) -> i32 {
        -date(timestamp_ms).get_timezone_offset() as i32
    }

    fn year_start(&self, timestamp_ms: i64) -> i64 {
        let year = date(timestamp_ms).get_full_year();
        Date::new_with_year_month_day(year, 0, 1).get_time() as i64
    }

    fn prefers_reduced_motion(&self) -> bool {
        let query = window().and_then(|window| window.match_media(REDUCED_MOTION_QUERY).ok()?);
        query.is_some_and(|query| query.matches())
    }

    fn read_stored(&self, key: &str) -> Option<String> {
        // Storage may be blocked; the defaults hold then.
        window()?.local_storage().ok()??.get_item(key).ok()?
    }

    fn write_stored(&self, key: &str, value: &str) {
        let storage = window().and_then(|window| window.local_storage().ok()?);
        let written = storage.map(|storage| storage.set_item(key, value));
        if let Some(Err(error)) = written {
            tracing::warn!("a setting was not saved: {}", describe(&error));
        }
    }

    fn request(&self, request: Request) -> LocalFuture<Result<String, RequestError>> {
        Box::pin(send(request))
    }

    fn events(&self, path: &str) -> EventFeed {
        events::open(path)
    }

    fn picture(
        &self,
        source: PictureSource,
    ) -> LocalFuture<Result<Arc<RenderImage>, PictureError>> {
        Box::pin(pictures::load(source))
    }

    fn save(&self, download: Download, _: &mut App) {
        if let Err(error) = dom::save(&download) {
            tracing::error!("could not save {}: {}", download.name, describe(&error));
        }
    }

    fn note_first_picture(&self) {
        dom::note_first_picture();
    }

    fn reload(&self) {
        // Refused only for a page that is not on screen any more.
        let _ = window().map(|window| window.location().reload());
    }
}

const REDUCED_MOTION_QUERY: &str = "(prefers-reduced-motion: reduce)";
const JSON_CONTENT_TYPE: &str = "application/json";

fn unreachable(cause: &JsValue) -> RequestError {
    RequestError::Unreachable(describe(cause))
}

async fn send(request: Request) -> Result<String, RequestError> {
    let options = options(&request).map_err(|cause| unreachable(&cause))?;
    let window = window().ok_or_else(|| RequestError::Unreachable("no window".to_owned()))?;
    let answer = JsFuture::from(window.fetch_with_str_and_init(&request.path, &options));
    let response: Response = answer
        .await
        .map_err(|cause| unreachable(&cause))?
        .unchecked_into();
    let text = response.text().map_err(|cause| unreachable(&cause))?;
    let text = JsFuture::from(text).await;
    let text = text
        .map_err(|cause| unreachable(&cause))?
        .as_string()
        .unwrap_or_default();
    if response.ok() {
        Ok(text)
    } else {
        Err(RequestError::refused(response.status(), &text))
    }
}

fn options(request: &Request) -> Result<RequestInit, JsValue> {
    let options = RequestInit::new();
    if let Some(body) = &request.body {
        let headers = Headers::new()?;
        headers.set("content-type", JSON_CONTENT_TYPE)?;
        options.set_method("POST");
        options.set_headers(&headers);
        options.set_body(&JsValue::from_str(body));
    }
    Ok(options)
}

use crate::dom::Guard;
use js_sys::{Error, JSON, TypeError};
use leptos::prelude::window;
use oi_core::storage::config::remote_data::SERVER_ERROR_STATUS;
use oi_core::storage::types::ApiError;
use serde::Serialize;
use serde::de::DeserializeOwned;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{AbortController, AbortSignal, Headers, RequestInit, Response};

const JSON_CONTENT_TYPE: &str = "application/json";

/// Why a request came to nothing. Its text is what the user sees.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum RequestError {
    /// No answer: the server is down or the connection dropped. Holds the browser's own words.
    #[error("{0}")]
    Unreachable(String),
    /// The server answered with an error.
    #[error("{message}")]
    Refused { status: u16, message: String },
    /// The answer is not the JSON this page expects.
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
}

/// Lets a handler that ends with an `Outcome` use `?` on a request.
impl From<RequestError> for String {
    fn from(error: RequestError) -> Self {
        error.to_string()
    }
}

/// What the browser threw: a `TypeError` when the connection failed.
fn thrown(cause: &JsValue) -> RequestError {
    let message = cause.dyn_ref::<Error>().map_or_else(
        || js_sys::JsString::from(cause.clone()).into(),
        |error| String::from(error.message()),
    );
    if cause.is_instance_of::<TypeError>() {
        RequestError::Unreachable(message)
    } else {
        RequestError::Unreadable(message)
    }
}

/// Cancels the requests its signal went to when dropped.
#[must_use = "dropping this cancels the request"]
pub struct Abort(Option<AbortController>);

impl Abort {
    #[expect(
        clippy::new_without_default,
        reason = "a default that cancels something reads badly"
    )]
    pub fn new() -> Self {
        Self(AbortController::new().ok())
    }

    pub fn signal(&self) -> Option<AbortSignal> {
        self.0.as_ref().map(AbortController::signal)
    }
}

impl Guard for Abort {}

impl Drop for Abort {
    fn drop(&mut self) {
        if let Some(controller) = &self.0 {
            controller.abort();
        }
    }
}

async fn send(path: &str, options: &RequestInit) -> Result<Response, RequestError> {
    let answer = JsFuture::from(window().fetch_with_str_and_init(path, options)).await;
    let response: Response = answer.map_err(|cause| thrown(&cause))?.unchecked_into();
    if response.ok() {
        return Ok(response);
    }
    let status = response.status();
    let body = text(&response).await.unwrap_or_default();
    let message = serde_json::from_str::<ApiError>(&body)
        .map_or_else(|_| format!("Request failed ({status})"), |body| body.error);
    Err(RequestError::Refused { status, message })
}

async fn text(response: &Response) -> Result<String, RequestError> {
    let pending = response.text().map_err(|cause| thrown(&cause))?;
    let text = JsFuture::from(pending)
        .await
        .map_err(|cause| thrown(&cause))?;
    Ok(text.as_string().unwrap_or_default())
}

async fn json<T: DeserializeOwned>(response: &Response) -> Result<T, RequestError> {
    let text = text(response).await?;
    serde_json::from_str(&text).map_err(|cause| match JSON::parse(&text) {
        // Not JSON at all: the browser's message is the one the app has always shown.
        Err(syntax) => thrown(&syntax),
        Ok(_) => RequestError::Unreadable(cause.to_string()),
    })
}

/// GETs `path` once. Pages' data goes through `use_remote_data`; this is for a request with
/// timing of its own, such as a search. Once the signal's `Abort` is dropped, ignore the result.
pub async fn get_json<T: DeserializeOwned>(
    path: &str,
    signal: Option<&AbortSignal>,
) -> Result<T, RequestError> {
    let options = RequestInit::new();
    options.set_signal(signal);
    json(&send(path, &options).await?).await
}

async fn post(path: &str, body: &impl Serialize) -> Result<Response, RequestError> {
    let body =
        serde_json::to_string(body).map_err(|cause| RequestError::Unreadable(cause.to_string()))?;
    let headers = Headers::new().map_err(|cause| thrown(&cause))?;
    headers
        .set("content-type", JSON_CONTENT_TYPE)
        .map_err(|cause| thrown(&cause))?;
    let options = RequestInit::new();
    options.set_method("POST");
    options.set_headers(&headers);
    options.set_body(&JsValue::from_str(&body));
    send(path, &options).await
}

/// Asks the server to do something. The result shows up in the live snapshot.
pub async fn post_json(path: &str, body: &impl Serialize) -> Result<(), RequestError> {
    post(path, body).await.map(|_| ())
}

/// `post_json` for the requests that answer with data.
pub async fn post_for_json<T: DeserializeOwned>(
    path: &str,
    body: &impl Serialize,
) -> Result<T, RequestError> {
    json(&post(path, body).await?).await
}

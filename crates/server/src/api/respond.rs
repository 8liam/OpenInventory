use axum::body::Body;
use axum::http::header::{CACHE_CONTROL, CONTENT_ENCODING, CONTENT_TYPE, VARY};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use bytes::Bytes;
use oi_core::storage::types::ApiError;
use serde::Serialize;

use super::failure::ApiFailure;
use super::guard::header_text;
use crate::compression::{BROTLI, EncodedBody, accepts, encode_body};
use crate::config::JSON_CONTENT_TYPE;

/// A body as it goes out, with the headers that describe it.
pub(super) fn written(
    status: StatusCode,
    content_type: &'static str,
    cache_control: Option<&'static str>,
    encoded: EncodedBody,
) -> Response {
    let mut response = (status, Body::from(encoded.body)).into_response();
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static(content_type));
    headers.insert(VARY, HeaderValue::from_static("accept-encoding"));
    if let Some(cache_control) = cache_control {
        headers.insert(CACHE_CONTROL, HeaderValue::from_static(cache_control));
    }
    if let Some(encoding) = encoded.encoding {
        headers.insert(CONTENT_ENCODING, HeaderValue::from_static(encoding));
    }
    response
}

/// Which encodings this client takes, and so how bodies are written for it.
#[derive(Clone, Debug, Default)]
pub(super) struct Encoding(Option<String>);

impl Encoding {
    /// `compress` is the server's own setting.
    pub(super) fn accepted_by(headers: &HeaderMap, compress: bool) -> Self {
        Self(header_text(headers, header::ACCEPT_ENCODING).filter(|_| compress))
    }

    /// A body with its headers, gzipped when worthwhile.
    pub(super) async fn body(
        &self,
        status: StatusCode,
        content_type: &'static str,
        cache_control: Option<&'static str>,
        body: Bytes,
    ) -> Response {
        let encoded = encode_body(body, content_type, self.0.as_deref()).await;
        written(status, content_type, cache_control, encoded)
    }

    pub(super) fn takes_brotli(&self) -> bool {
        accepts(self.0.as_deref(), BROTLI)
    }

    /// A 200 with JSON that has been written already.
    pub(super) async fn json_text(&self, json: impl Into<Bytes>) -> Response {
        self.body(StatusCode::OK, JSON_CONTENT_TYPE, None, json.into())
            .await
    }

    pub(super) async fn json(&self, value: &impl Serialize) -> Result<Response, ApiFailure> {
        let json = serde_json::to_vec(value)?;
        Ok(self.json_text(json).await)
    }

    pub(super) async fn error(&self, status: StatusCode, message: impl Into<String>) -> Response {
        let error = ApiError {
            error: message.into(),
        };
        // Text always has a JSON form.
        let json = serde_json::to_vec(&error).unwrap_or_default();
        self.body(status, JSON_CONTENT_TYPE, None, json.into())
            .await
    }

    pub(super) async fn failure(&self, failure: ApiFailure) -> Response {
        let (status, message) = failure.answer();
        self.error(status, message).await
    }
}

//! Fetching over HTTP, behind a trait so tests can answer instead of the network.

mod client;
mod config;
mod tls;

use std::time::Duration;

use bytes::Bytes;
use futures_util::future::BoxFuture;
use serde::de::DeserializeOwned;

pub use client::HttpClient;

const BYTE_ORDER_MARK: char = '\u{FEFF}';

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchRequest {
    pub url: String,
    pub headers: Vec<(&'static str, String)>,
    /// Limit on the whole exchange, body included.
    pub timeout: Duration,
}

impl FetchRequest {
    pub fn get(url: String, timeout: Duration) -> Self {
        Self {
            url,
            headers: Vec::new(),
            timeout,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FetchResponse {
    pub status: u16,
    /// Where the response came from after redirects.
    pub url: String,
    pub body: Bytes,
}

impl FetchResponse {
    /// `response.ok`
    pub fn is_ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// `response.text()`: broken UTF-8 is replaced and a byte order mark dropped.
    pub fn text(&self) -> String {
        let text = String::from_utf8_lossy(&self.body);
        match text.strip_prefix(BYTE_ORDER_MARK) {
            Some(rest) => rest.to_owned(),
            None => text.into_owned(),
        }
    }

    /// `response.json()`
    pub fn json<T: DeserializeOwned>(&self) -> serde_json::Result<T> {
        serde_json::from_str(&self.text())
    }
}

/// Why no response arrived. The messages are the ones Node's `fetch` gave, and reach the user.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum FetchError {
    /// The cause, for the log.
    #[error("fetch failed")]
    Failed(String),
    #[error("The operation was aborted due to timeout")]
    TimedOut,
}

pub trait Fetch: Send + Sync + 'static {
    fn fetch(&self, request: FetchRequest) -> BoxFuture<'_, Result<FetchResponse, FetchError>>;
}

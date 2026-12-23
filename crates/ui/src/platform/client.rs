//! HTTP/1.1 to the server in this process. One connection per request: it is on this machine.

use super::event_text::EventText;
use super::{Request, RequestError};
use base64::Engine;
use base64::prelude::BASE64_STANDARD;
use http_body_util::{BodyExt, Full};
use hyper::body::{Bytes, Incoming};
use hyper::client::conn::http1;
use hyper::header::{AUTHORIZATION, CONTENT_TYPE, HOST, HeaderValue, InvalidHeaderValue};
use hyper::{Method, Response};
use hyper_util::rt::TokioIo;
use oi_server::config::Password;
use std::net::SocketAddr;
use tokio::net::TcpStream;

const JSON_CONTENT_TYPE: &str = "application/json";

/// Asks one server, and signs in to it with every request.
#[derive(Clone)]
pub struct Client {
    server: SocketAddr,
    /// Marked as sensitive, so it prints as hidden.
    credentials: HeaderValue,
}

fn unreachable(cause: impl std::fmt::Display) -> RequestError {
    RequestError::Unreachable(cause.to_string())
}

impl Client {
    pub fn new(server: SocketAddr, password: &Password) -> Result<Self, InvalidHeaderValue> {
        // The server does not look at the name before the colon.
        let pair = BASE64_STANDARD.encode(format!(":{}", password.expose()));
        let mut credentials = HeaderValue::try_from(format!("Basic {pair}"))?;
        credentials.set_sensitive(true);
        Ok(Self {
            server,
            credentials,
        })
    }

    /// The same client with another server.
    #[cfg(feature = "fixture")]
    #[cfg(test)]
    pub fn at(self, server: SocketAddr) -> Self {
        Self { server, ..self }
    }

    /// Whether the password is somewhere in `content`.
    #[cfg(feature = "fixture")]
    #[cfg(test)]
    pub fn is_known_from(&self, content: &[u8]) -> bool {
        let pair = self.credentials.as_bytes().strip_prefix(b"Basic ").unwrap();
        let pair = BASE64_STANDARD.decode(pair).unwrap();
        content
            .windows(pair.len() - 1)
            .any(|part| part == &pair[1..])
    }

    async fn send(&self, request: Request) -> Result<Response<Incoming>, RequestError> {
        let stream = TcpStream::connect(self.server).await.map_err(unreachable)?;
        let (mut sender, connection) = http1::handshake(TokioIo::new(stream))
            .await
            .map_err(unreachable)?;
        // Ends with the response's body.
        tokio::spawn(connection);
        let mut builder = hyper::Request::builder()
            .uri(request.path)
            .header(HOST, self.server.to_string())
            .header(AUTHORIZATION, &self.credentials);
        if request.body.is_some() {
            builder = builder
                .method(Method::POST)
                .header(CONTENT_TYPE, JSON_CONTENT_TYPE);
        }
        let body = Full::new(Bytes::from(request.body.unwrap_or_default()));
        let request = builder.body(body).map_err(unreachable)?;
        let response = sender.send_request(request).await.map_err(unreachable)?;
        if response.status().is_success() {
            return Ok(response);
        }
        let status = response.status().as_u16();
        let body = collect(response).await.unwrap_or_default();
        Err(RequestError::refused(
            status,
            &String::from_utf8_lossy(&body),
        ))
    }

    pub async fn text(&self, request: Request) -> Result<String, RequestError> {
        let bytes = collect(self.send(request).await?).await?;
        String::from_utf8(bytes.into()).map_err(|cause| RequestError::Unreadable(cause.to_string()))
    }

    /// Hands every message of the event stream at `path` to `receive`, until the stream ends.
    pub async fn follow(&self, path: String, receive: impl Fn(String)) -> Result<(), RequestError> {
        let mut response = self.send(Request { path, body: None }).await?;
        let mut text = EventText::default();
        while let Some(frame) = response.frame().await {
            if let Some(bytes) = frame.map_err(unreachable)?.data_ref() {
                text.push(bytes).into_iter().for_each(&receive);
            }
        }
        Ok(())
    }
}

async fn collect(response: Response<Incoming>) -> Result<Bytes, RequestError> {
    let body = response.into_body().collect().await;
    Ok(body.map_err(unreachable)?.to_bytes())
}

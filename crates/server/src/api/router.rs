use std::sync::Arc;

use axum::Router;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderName, HeaderValue, Method, StatusCode, header};
use axum::response::{IntoResponse, Response};
use bytes::Bytes;
use futures_util::stream;
use url::Url;

use super::app::App;
use super::config::{API_PREFIX, HEALTH_BODY, HEALTH_PATH, URL_BASE, message};
use super::failure::ApiFailure;
use super::respond::Encoding;
use super::{body, guard, reads, static_files, writes};
use crate::blocking::BlockingError;
use crate::config::SECURITY_HEADERS;
use crate::config::server_limits::BASIC_AUTH_REALM;

/// One handler answers every path. Which checks run, and whether an unknown path is JSON or a
/// page, depends on the order below, which axum's own routing can't express.
pub(super) fn router(app: Arc<App>) -> Router {
    Router::new().fallback(handle).with_state(app)
}

async fn handle(State(app): State<Arc<App>>, request: Request) -> Response {
    let encoding = Encoding::accepted_by(request.headers(), app.settings.compress);
    let mut response = match answer(&app, request, &encoding).await {
        Ok(response) => response,
        Err(failure) => encoding.failure(failure).await,
    };
    // Every response carries them: health, the password challenge, streams, files and errors.
    for (name, value) in SECURITY_HEADERS {
        let headers = response.headers_mut();
        headers.insert(
            HeaderName::from_static(name),
            HeaderValue::from_static(value),
        );
    }
    response
}

/// The URL with its path resolved: `..` never gets past here, written plainly or as `%2e%2e`.
///
/// A target starting with two slashes names a host, not a path, and `\\` reads as `/` in a URL.
fn requested_url(request: &Request) -> Result<Url, ApiFailure> {
    let target = request
        .uri()
        .path_and_query()
        .map_or("", |target| target.as_str());
    target
        .strip_prefix('/')
        .filter(|rest| !rest.starts_with(['/', '\\']))
        .and_then(|_| Url::parse(&format!("{URL_BASE}{target}")).ok())
        .ok_or_else(|| ApiFailure::bad_request(message::MALFORMED_TARGET))
}

/// Sent in chunks, without a length, as Node did.
fn healthy() -> Response {
    let body = stream::iter([Ok::<_, std::convert::Infallible>(Bytes::from_static(
        HEALTH_BODY.as_bytes(),
    ))]);
    Body::from_stream(body).into_response()
}

fn password_challenge() -> Response {
    let challenge = format!(r#"Basic realm="{BASIC_AUTH_REALM}", charset="UTF-8""#);
    (
        StatusCode::UNAUTHORIZED,
        [(header::WWW_AUTHENTICATE, challenge)],
    )
        .into_response()
}

async fn answer(
    app: &Arc<App>,
    request: Request,
    encoding: &Encoding,
) -> Result<Response, ApiFailure> {
    let url = requested_url(&request)?;
    if url.path() == HEALTH_PATH {
        return Ok(healthy());
    }
    guard::check_host(&app.settings, request.headers())?;
    if !guard::is_authorized(app.settings.password.as_deref(), request.headers()) {
        return Ok(password_challenge());
    }
    let method = request.method().clone();
    let answered = match method {
        Method::GET => reads::answer(app, &url, encoding).await?,
        Method::POST => write(app, &url, request, encoding).await?,
        _ => None,
    };
    if let Some(response) = answered {
        return Ok(response);
    }
    let not_found = encoding.error(StatusCode::NOT_FOUND, message::NOT_FOUND);
    if url.path().starts_with(API_PREFIX) {
        return Ok(not_found.await);
    }
    if method != Method::GET && method != Method::HEAD {
        let refused = encoding.error(StatusCode::METHOD_NOT_ALLOWED, message::METHOD_NOT_ALLOWED);
        return Ok(refused.await);
    }
    match &app.settings.web_dir {
        Some(web_dir) => static_files::answer(web_dir, url.path(), encoding).await,
        None => Ok(not_found.await),
    }
}

async fn write(
    app: &Arc<App>,
    url: &Url,
    request: Request,
    encoding: &Encoding,
) -> Result<Option<Response>, ApiFailure> {
    guard::check_write(request.headers())?;
    let body = body::read(request.into_body()).await?;
    let (app, url, encoding) = (Arc::clone(app), url.clone(), encoding.clone());
    // On its own, because this future is dropped when the browser goes away, and what a write
    // has started must not stop halfway.
    let written = tokio::spawn(async move { writes::answer(&app, &url, &body, &encoding).await });
    written.await.map_err(BlockingError::from)?
}

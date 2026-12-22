use std::error::Error as _;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use reqwest::redirect;

use super::config::{MAX_REDIRECTS, USER_AGENT};
use super::{Fetch, FetchError, FetchRequest, FetchResponse, tls};

/// The real network. Clones share one connection pool.
#[derive(Clone)]
pub struct HttpClient(reqwest::Client);

impl HttpClient {
    pub fn new() -> Result<Self, FetchError> {
        let tls = tls::client_config().map_err(|error| FetchError::Failed(error.to_string()))?;
        reqwest::Client::builder()
            .tls_backend_preconfigured(tls)
            .user_agent(USER_AGENT)
            .redirect(redirect::Policy::limited(MAX_REDIRECTS))
            .build()
            .map(Self)
            .map_err(fetch_error)
    }

    async fn send(&self, request: FetchRequest) -> Result<FetchResponse, FetchError> {
        let mut builder = self.0.get(&request.url).timeout(request.timeout);
        for (name, value) in &request.headers {
            builder = builder.header(*name, value);
        }
        let response = builder.send().await.map_err(fetch_error)?;
        Ok(FetchResponse {
            status: response.status().as_u16(),
            url: response.url().to_string(),
            body: response.bytes().await.map_err(fetch_error)?,
        })
    }
}

impl Fetch for HttpClient {
    fn fetch(&self, request: FetchRequest) -> BoxFuture<'_, Result<FetchResponse, FetchError>> {
        self.send(request).boxed()
    }
}

fn fetch_error(error: reqwest::Error) -> FetchError {
    if error.is_timeout() {
        return FetchError::TimedOut;
    }
    // The URL is left out: a history URL names the account.
    let error = error.without_url();
    let cause = error.source().map(|source| format!(": {source}"));
    FetchError::Failed(format!("{error}{}", cause.unwrap_or_default()))
}

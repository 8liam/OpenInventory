use std::error::Error as _;

use futures_util::FutureExt;
use futures_util::future::BoxFuture;
use reqwest::redirect;

use super::config::{MAX_REDIRECTS, USER_AGENT};
use super::{Fetch, FetchError, FetchRequest, FetchResponse, Redirects, tls};

/// The real network. Clones share their connection pools.
#[derive(Clone)]
pub struct HttpClient {
    following: reqwest::Client,
    /// A client has one policy for all its requests.
    refusing: reqwest::Client,
}

impl HttpClient {
    pub fn new() -> Result<Self, FetchError> {
        let tls = tls::client_config().map_err(|error| FetchError::Failed(error.to_string()))?;
        let client = |redirects| {
            reqwest::Client::builder()
                .tls_backend_preconfigured(tls.clone())
                .user_agent(USER_AGENT)
                .redirect(redirects)
                .build()
                .map_err(fetch_error)
        };
        Ok(Self {
            following: client(redirect::Policy::limited(MAX_REDIRECTS))?,
            refusing: client(redirect::Policy::none())?,
        })
    }

    async fn send(&self, request: FetchRequest) -> Result<FetchResponse, FetchError> {
        let client = match request.redirects {
            Redirects::Follow => &self.following,
            Redirects::Refuse => &self.refusing,
        };
        let mut builder = client.get(&request.url).timeout(request.timeout);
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

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::*;

    /// Gives every caller `answer`. Returns its address and how many callers it had.
    async fn serve(answer: String) -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = format!("http://{}/", listener.local_addr().unwrap());
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = Arc::clone(&calls);
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                counted.fetch_add(1, Ordering::SeqCst);
                let _ = stream.read(&mut [0; 4096]).await;
                let _ = stream.write_all(answer.as_bytes()).await;
            }
        });
        (address, calls)
    }

    #[tokio::test]
    async fn a_refused_redirect_never_reaches_the_other_host() {
        let head = "connection: close\r\ncontent-length: ";
        let (inside, calls) = serve(format!("HTTP/1.1 200 OK\r\n{head}6\r\n\r\nsecret")).await;
        let (outside, _) = serve(format!(
            "HTTP/1.1 302 Found\r\nlocation: {inside}\r\n{head}0\r\n\r\n"
        ))
        .await;
        let client = HttpClient::new().unwrap();
        let request = FetchRequest::get(outside, Duration::from_secs(10));

        let refused = client.fetch(request.clone().without_redirects()).await;
        assert_eq!(refused.unwrap().status, 302);
        assert_eq!(calls.load(Ordering::SeqCst), 0);

        let followed = client.fetch(request).await.unwrap();
        assert_eq!((followed.status, followed.url), (200, inside));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }
}

use std::error::Error as _;
use std::time::Duration;

use futures_util::future::BoxFuture;
use futures_util::{FutureExt, StreamExt, stream};
use reqwest::header::LOCATION;
use reqwest::redirect;
use tokio::time::timeout;

use super::config::{MAX_REDIRECTS, USER_AGENT};
use super::{Fetch, FetchError, FetchRequest, FetchResponse, OpenResponse, Redirects, tls};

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

    /// For what is too big to hold in memory: the body is read as it arrives, and a redirect is the
    /// answer itself. `patience` is how long the answer may take, and then every part of the body.
    pub async fn open(&self, url: &str, patience: Duration) -> Result<OpenResponse, FetchError> {
        let timed_out = |_| FetchError::TimedOut;
        let sending = self.refusing.get(url).send();
        let response = timeout(patience, sending).await.map_err(timed_out)?;
        let response = response.map_err(fetch_error)?;
        let location = response.headers().get(LOCATION);
        let location = location.and_then(|location| location.to_str().ok());
        Ok(OpenResponse {
            status: response.status().as_u16(),
            location: location.map(str::to_owned),
            body: stream::try_unfold(response, move |mut response| async move {
                let part = timeout(patience, response.chunk()).await;
                let part = part.map_err(timed_out)?.map_err(fetch_error)?;
                Ok(part.map(|part| (part, response)))
            })
            .boxed(),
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

    #[tokio::test]
    async fn an_open_response_says_where_a_redirect_goes_and_that_a_body_was_cut_off() {
        let patience = Duration::from_secs(10);
        let client = HttpClient::new().unwrap();
        let head = "connection: close\r\ncontent-length: ";
        let (moved, _) = serve(format!(
            "HTTP/1.1 302 Found\r\nlocation: https://example.com/a\r\n{head}0\r\n\r\n"
        ))
        .await;
        let answer = client.open(&moved, patience).await.unwrap();
        assert_eq!(answer.status, 302);
        assert_eq!(answer.location.as_deref(), Some("https://example.com/a"));

        let (whole, _) = serve(format!("HTTP/1.1 200 OK\r\n{head}6\r\n\r\nsecret")).await;
        let parts: Vec<_> = client
            .open(&whole, patience)
            .await
            .unwrap()
            .body
            .collect()
            .await;
        let parts: Result<Vec<_>, _> = parts.into_iter().collect();
        assert_eq!(parts.unwrap().concat(), b"secret");

        let (cut, _) = serve(format!("HTTP/1.1 200 OK\r\n{head}9\r\n\r\nsecret")).await;
        let parts: Vec<_> = client
            .open(&cut, patience)
            .await
            .unwrap()
            .body
            .collect()
            .await;
        assert!(parts.last().unwrap().is_err());
    }
}

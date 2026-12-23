//! Reads the files of a release. Only GitHub is asked, also after a redirect, and nothing is read
//! past its limit.

use super::config::{HOSTS, MANIFEST_LIMIT, MAX_REDIRECTS, PATIENCE};
use super::manifest::Package;
use super::store::{CheckError, Checker};
use futures::future::BoxFuture;
use futures::{FutureExt, StreamExt};
use oi_server::http::{FetchError, HttpClient, OpenResponse};
use std::fs::File;
use std::io::{self, Write as _};
use url::Url;

const OK: u16 = 200;
const REDIRECTS: [u16; 5] = [301, 302, 303, 307, 308];

/// The internet, one answer at a time. Whoever implements it follows no redirects.
pub trait Web: Send + Sync + 'static {
    fn open<'a>(&'a self, url: &'a Url) -> BoxFuture<'a, Result<OpenResponse, FetchError>>;
}

impl Web for HttpClient {
    fn open<'a>(&'a self, url: &'a Url) -> BoxFuture<'a, Result<OpenResponse, FetchError>> {
        HttpClient::open(self, url.as_str(), PATIENCE).boxed()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum DownloadError {
    #[error(transparent)]
    Fetch(#[from] FetchError),
    #[error("the server answered with {0}")]
    Status(u16),
    #[error("a redirect without a valid address")]
    Address(#[from] url::ParseError),
    #[error("{0:?} is not where releases come from")]
    Host(String),
    #[error("too many redirects")]
    Redirects,
    #[error("the answer is longer than it may be")]
    TooLong,
    #[error("the answer is not text")]
    NotText,
    #[error(transparent)]
    Check(#[from] CheckError),
    #[error("cannot write the download: {0}")]
    Write(#[from] io::Error),
}

fn may_ask(url: &Url) -> bool {
    url.scheme() == "https"
        && url.port().is_none()
        && url.username().is_empty()
        && url.password().is_none()
        && url.host_str().is_some_and(|host| HOSTS.contains(&host))
}

async fn follow(web: &dyn Web, mut url: Url) -> Result<OpenResponse, DownloadError> {
    for _ in 0..=MAX_REDIRECTS {
        if !may_ask(&url) {
            // The rest of the address can have a signature in it.
            let host = url.host_str().unwrap_or_default();
            return Err(DownloadError::Host(format!("{}://{host}", url.scheme())));
        }
        let answer = web.open(&url).await?;
        if answer.status == OK {
            return Ok(answer);
        }
        if !REDIRECTS.contains(&answer.status) {
            return Err(DownloadError::Status(answer.status));
        }
        url = url.join(&answer.location.unwrap_or_default())?;
    }
    Err(DownloadError::Redirects)
}

/// A small text file.
pub async fn text(web: &dyn Web, url: Url) -> Result<String, DownloadError> {
    let mut body = follow(web, url).await?.body;
    let mut content = Vec::new();
    while let Some(part) = body.next().await {
        content.extend_from_slice(&part?);
        if content.len() as u64 > MANIFEST_LIMIT {
            return Err(DownloadError::TooLong);
        }
    }
    String::from_utf8(content).map_err(|_| DownloadError::NotText)
}

/// Writes a package to `file` and returns once it is whole and what the manifest promised.
pub async fn package(
    web: &dyn Web,
    url: Url,
    package: &Package,
    mut file: File,
) -> Result<(), DownloadError> {
    let mut body = follow(web, url).await?.body;
    let mut checker = Checker::new(package);
    while let Some(part) = body.next().await {
        let part = part?;
        checker.add(&part)?;
        file.write_all(&part)?;
    }
    checker.finish()?;
    file.sync_all()?;
    Ok(())
}

//! Checks against a made-up GitHub.

use super::Found;
use super::fetch::{DownloadError, Web};
use super::github::{Search, UpdateError, Way};
use super::store::{CheckError, Store, Stored};
use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use futures::future::BoxFuture;
use futures::{FutureExt, StreamExt, stream};
use oi_server::http::{FetchError, OpenResponse};
use semver::Version;
use sha2::{Digest, Sha512};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::sync::Mutex;
use tempfile::TempDir;
use url::Url;

const APP: &[u8] = b"a whole new app";
const NAME: &str = "OpenInventory-1.10.0-linux-x86_64.AppImage";
const MANIFEST_URL: &str =
    "https://github.com/8liam/OpenInventory/releases/latest/download/latest-linux.yml";
const APP_URL: &str = "https://github.com/8liam/OpenInventory/releases/download/v1.10.0/OpenInventory-1.10.0-linux-x86_64.AppImage";
const STORAGE: &str = "https://release-assets.githubusercontent.com/file?signature=1";

enum Answer {
    Body(Vec<u8>),
    /// Without the last part.
    CutOff(Vec<u8>),
    To(&'static str),
    Status(u16),
}

struct FakeGitHub {
    answers: HashMap<&'static str, Answer>,
    asked: Mutex<Vec<String>>,
}

impl Web for FakeGitHub {
    fn open<'a>(&'a self, url: &'a Url) -> BoxFuture<'a, Result<OpenResponse, FetchError>> {
        self.asked.lock().unwrap().push(url.to_string());
        let (status, location, body) = match self.answers.get(url.as_str()) {
            Some(Answer::Body(body)) => (
                200,
                None,
                body.chunks(4).map(|part| Ok(part.to_vec())).collect(),
            ),
            Some(Answer::CutOff(body)) => {
                let lost = Err(FetchError::Failed("connection reset".to_owned()));
                (200, None, vec![Ok(body.clone()), lost])
            }
            Some(Answer::To(address)) => (302, Some((*address).to_owned()), Vec::new()),
            Some(Answer::Status(status)) => (*status, None, Vec::new()),
            None => (404, None, Vec::new()),
        };
        let body = body.into_iter().map(|part| part.map(Into::into));
        let answer = OpenResponse {
            status,
            location,
            body: stream::iter(body).boxed(),
        };
        async move { Ok(answer) }.boxed()
    }
}

fn manifest(version: &str, sum_of: &[u8], size: usize) -> String {
    let sum = STANDARD.encode(Sha512::digest(sum_of));
    format!(
        "version: {version}\nfiles:\n  - url: {NAME}\n    sha512: {sum}\n    size: {size}\npath: {NAME}\nsha512: {sum}\nreleaseDate: '2026-12-20T04:20:00.952Z'\n"
    )
}

struct Check {
    github: FakeGitHub,
    search: Search,
    folder: TempDir,
}

impl Check {
    /// A release 1.10.0 that has everything in order, seen by a version 1.9.0.
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        let store = Store::new(folder.path().join("updates"));
        let answers = HashMap::from([
            (
                MANIFEST_URL,
                Answer::Body(manifest("1.10.0", APP, APP.len()).into()),
            ),
            (APP_URL, Answer::To(STORAGE)),
            (STORAGE, Answer::Body(APP.to_vec())),
        ]);
        Self {
            github: FakeGitHub {
                answers,
                asked: Mutex::default(),
            },
            search: Search {
                current: Version::new(1, 9, 0),
                manifest: "latest-linux.yml",
                way: Way::Itself {
                    ending: ".AppImage",
                    store,
                },
            },
            folder,
        }
    }

    fn with(mut self, url: &'static str, answer: Answer) -> Self {
        self.github.answers.insert(url, answer);
        self
    }

    fn with_manifest(self, manifest: String) -> Self {
        self.with(MANIFEST_URL, Answer::Body(manifest.into()))
    }

    async fn run(&self) -> Result<Option<Found>, UpdateError> {
        self.search.run(&self.github).await
    }

    fn asked(&self) -> Vec<String> {
        std::mem::take(&mut self.github.asked.lock().unwrap())
    }

    fn folder(&self) -> PathBuf {
        self.folder.path().join("updates")
    }

    fn files(&self) -> Vec<String> {
        let files = fs::read_dir(self.folder()).unwrap();
        let names = files.map(|file| file.unwrap().file_name().into_string().unwrap());
        names.collect()
    }

    /// Fails unless the check fails and leaves nothing that could be installed.
    async fn refuses(&self) -> UpdateError {
        let error = self.run().await.unwrap_err();
        assert!(
            !self.folder().join(NAME).exists(),
            "{error} but it is there"
        );
        error
    }
}

fn stored(found: Option<Found>) -> Stored {
    match found {
        Some(Found::Ready(version, stored)) => {
            assert_eq!(version, Version::new(1, 10, 0));
            stored
        }
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn a_newer_version_is_downloaded_through_githubs_redirect_and_only_once() {
    let check = Check::new();
    let first = stored(check.run().await.unwrap());
    assert_eq!(fs::read(&first.path).unwrap(), APP);
    assert_eq!(check.files(), [NAME]);
    assert_eq!(check.asked(), [MANIFEST_URL, APP_URL, STORAGE]);

    assert_eq!(stored(check.run().await.unwrap()), first);
    assert_eq!(check.asked(), [MANIFEST_URL]);

    // One that was changed meanwhile is fetched again.
    fs::write(&first.path, b"something else!").unwrap();
    assert!(first.check().is_err());
    stored(check.run().await.unwrap()).check().unwrap();
}

#[tokio::test]
async fn versions_are_compared_as_numbers_and_an_old_one_is_no_update() {
    for (current, is_update) in [
        ("1.9.0", true),
        ("1.9.99", true),
        ("0.11.0", true),
        ("1.10.0", false),
        ("1.10.1", false),
        ("2.0.0", false),
        ("1.100.0", false),
    ] {
        let mut check = Check::new();
        check.search.current = Version::parse(current).unwrap();
        let found = check.run().await.unwrap();
        assert_eq!(found.is_some(), is_update, "{current}");
        assert_eq!(check.asked().len() > 1, is_update, "{current}");
    }
}

#[tokio::test]
async fn without_an_update_nothing_of_earlier_ones_stays() {
    let mut check = Check::new();
    let old = check.folder().join("pending");
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join("OpenInventory-0.11.0.exe"), b"old").unwrap();
    fs::write(check.folder().join("installer.exe"), b"old").unwrap();
    check.search.current = Version::new(1, 10, 0);
    assert_eq!(check.run().await.unwrap(), None);
    assert!(check.files().is_empty());
}

#[tokio::test]
async fn a_package_with_another_sum_is_refused() {
    let wrong = manifest("1.10.0", b"a whole old app", APP.len());
    let check = Check::new().with_manifest(wrong);
    let error = check.refuses().await;
    assert!(matches!(
        error,
        UpdateError::Download(DownloadError::Check(CheckError::Sum))
    ));
}

#[tokio::test]
async fn a_package_that_is_cut_off_is_refused_and_fetched_again() {
    let half = APP[..8].to_vec();
    let check = Check::new().with(STORAGE, Answer::Body(half.clone()));
    let error = check.refuses().await;
    let cut_off = CheckError::CutOff {
        found: 8,
        expected: APP.len() as u64,
    };
    assert_eq!(error.to_string(), cut_off.to_string());
    let check = check.with(STORAGE, Answer::CutOff(half));
    check.refuses().await;
    let check = check.with(STORAGE, Answer::Body(APP.to_vec()));
    stored(check.run().await.unwrap());
    assert_eq!(check.files(), [NAME]);
}

#[tokio::test]
async fn nothing_is_read_past_its_limit() {
    let mut longer = APP.to_vec();
    longer.extend_from_slice(b" and more");
    let check = Check::new().with(STORAGE, Answer::Body(longer));
    let error = check.refuses().await;
    assert!(matches!(
        error,
        UpdateError::Download(DownloadError::Check(CheckError::TooLarge(_)))
    ));
    let endless = "x: y\n".repeat(20_000);
    let error = Check::new().with_manifest(endless).refuses().await;
    assert!(matches!(
        error,
        UpdateError::Download(DownloadError::TooLong)
    ));
}

#[tokio::test]
async fn only_github_is_asked() {
    for foreign in [
        "https://example.com/app",
        "http://github.com/app",
        "https://github.com.example.com/app",
        "https://raw.githubusercontent.com/someone/evil/main/app",
        "https://github.com@example.com/app",
        "https://github.com:8443/app",
        "//example.com/app",
        "file:///etc/passwd",
    ] {
        for start in [MANIFEST_URL, APP_URL] {
            let check = Check::new().with(start, Answer::To(foreign));
            let error = check.refuses().await;
            let is_host = matches!(error, UpdateError::Download(DownloadError::Host(_)));
            assert!(is_host, "{foreign}: {error}");
            assert_eq!(check.asked().last().unwrap(), start, "{foreign}");
        }
    }
}

#[tokio::test]
async fn redirects_end() {
    let check = Check::new().with(APP_URL, Answer::To(APP_URL));
    let error = check.refuses().await;
    assert!(matches!(
        error,
        UpdateError::Download(DownloadError::Redirects)
    ));
    // The manifest, the package and five redirects.
    assert_eq!(check.asked().len(), 7);
    let error = Check::new()
        .with(MANIFEST_URL, Answer::Status(503))
        .refuses()
        .await;
    assert!(matches!(
        error,
        UpdateError::Download(DownloadError::Status(503))
    ));
}

#[tokio::test]
async fn where_the_user_downloads_it_only_the_version_is_read() {
    let mut check = Check::new();
    check.search.way = Way::ByHand;
    let found = check.run().await.unwrap();
    assert_eq!(found, Some(Found::Available(Version::new(1, 10, 0))));
    assert_eq!(check.asked(), [MANIFEST_URL]);
    check.search.current = Version::new(1, 10, 0);
    assert_eq!(check.run().await.unwrap(), None);
}

#[cfg(unix)]
#[tokio::test]
async fn nobody_else_can_change_a_download() {
    use std::os::unix::fs::{PermissionsExt, symlink};
    let check = Check::new();
    fs::create_dir(check.folder()).unwrap();
    fs::set_permissions(check.folder(), fs::Permissions::from_mode(0o777)).unwrap();
    stored(check.run().await.unwrap());
    let mode = fs::metadata(check.folder()).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o700);

    // A link could lead to a folder that others may write to.
    let check = Check::new();
    let elsewhere = check.folder.path().join("elsewhere");
    fs::create_dir(&elsewhere).unwrap();
    symlink(&elsewhere, check.folder()).unwrap();
    check.refuses().await;
}

/// The tests of `rust.yml` are built with a version, as a package is.
#[test]
fn an_app_with_made_up_accounts_is_no_package() {
    assert_eq!(super::github::PACKAGED_AS, None);
}

/// The real network and the newest release: `cargo test -p oi-ui --lib -- --ignored`.
#[tokio::test]
#[ignore = "downloads the newest release from GitHub"]
async fn the_newest_release_can_be_downloaded() {
    let mut check = Check::new();
    check.search.current = Version::new(0, 1, 0);
    let web = oi_server::http::HttpClient::new().unwrap();
    let found = check.search.run(&web).await.unwrap();
    let Some(Found::Ready(version, stored)) = found else {
        panic!("{found:?}");
    };
    stored.check().unwrap();
    println!("{version}: {}", stored.path.display());
}

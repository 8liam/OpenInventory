//! Looks for a newer version on GitHub, the way electron-updater did.
//!
//! What is trusted: the release's manifest, because it comes over HTTPS from this repository, and with
//! it the package that has the manifest's sha512. Nothing is signed.

use super::config::{FILES, NEWEST_FILES};
use super::fetch::{self, DownloadError, Web};
use super::install::{InstallError, Moment, Next};
use super::manifest::{Manifest, ManifestError};
use super::store::{Store, Stored};
use super::{Found, Outside};
use crate::platform::LocalFuture;
use oi_server::http::HttpClient;
use semver::Version;
use std::sync::Arc;
use tokio::runtime::Handle;
use url::Url;

/// The version this build was packaged as, from the release's tag. A build without it is somebody's
/// own and is left alone, and so is one with the made-up accounts, which must not ask GitHub.
pub(super) const PACKAGED_AS: Option<&str> = if cfg!(feature = "fixture") {
    None
} else {
    option_env!("OPENINVENTORY_VERSION")
};

#[derive(Debug, thiserror::Error)]
pub enum UpdateError {
    #[error(transparent)]
    Download(#[from] DownloadError),
    #[error(transparent)]
    Manifest(#[from] ManifestError),
    #[error("release {0} has no package for this system")]
    NoPackage(Version),
    #[error("the check ended early: {0}")]
    Stopped(#[from] tokio::task::JoinError),
}

/// How a system gets its updates.
#[derive(Clone, Debug)]
pub enum Way {
    /// The app fetches and installs the file with this ending.
    Itself { ending: &'static str, store: Store },
    /// The user downloads it. macOS lets only signed apps replace themselves.
    ByHand,
}

/// What a check needs to know.
#[derive(Clone, Debug)]
pub struct Search {
    pub current: Version,
    pub manifest: &'static str,
    pub way: Way,
}

impl Search {
    /// The newer version, downloaded and checked where the app installs it itself.
    pub async fn run(&self, web: &dyn Web) -> Result<Option<Found>, UpdateError> {
        let address = |text: String| Url::parse(&text).map_err(DownloadError::from);
        let manifest = address(format!("{NEWEST_FILES}{}", self.manifest))?;
        let manifest = Manifest::read(&fetch::text(web, manifest).await?)?;
        let version = manifest.version.clone();
        let is_newer = version > self.current;
        let Way::Itself { ending, store } = &self.way else {
            return Ok(is_newer.then_some(Found::Available(version)));
        };
        if !is_newer {
            store.clear();
            return Ok(None);
        }
        let package = manifest.package(ending);
        let package = package.ok_or_else(|| UpdateError::NoPackage(version.clone()))?;
        if let Some(stored) = store.find(&package) {
            return Ok(Some(Found::Ready(version, stored)));
        }
        let from = address(format!("{FILES}v{version}/{}", package.name))?;
        let file = store.start().map_err(DownloadError::from)?;
        fetch::package(web, from, &package, file).await?;
        let stored = store.keep(&package).map_err(DownloadError::from)?;
        Ok(Some(Found::Ready(version, stored)))
    }
}

/// The real [`Outside`]: GitHub, and this system's way to install.
pub struct GitHub {
    web: Arc<HttpClient>,
    runtime: Handle,
    search: Arc<Search>,
    #[cfg(target_os = "linux")]
    running: std::path::PathBuf,
}

impl GitHub {
    /// None for a build that is not a package.
    pub fn for_this_package(runtime: Handle) -> Option<Self> {
        let current = Version::parse(PACKAGED_AS?).ok()?;
        #[cfg(target_os = "linux")]
        let running = super::install::appimage::own_file()?;
        let itself = |ending| {
            let store = Store::of_this_user()?;
            Some(Way::Itself { ending, store })
        };
        let (manifest, way) = if cfg!(windows) {
            ("latest.yml", itself(".exe")?)
        } else if cfg!(target_os = "macos") {
            ("latest-mac.yml", Way::ByHand)
        } else {
            ("latest-linux.yml", itself(".AppImage")?)
        };
        let web = HttpClient::new()
            .inspect_err(|error| tracing::warn!(%error, "there are no update checks"))
            .ok()?;
        Some(Self {
            web: Arc::new(web),
            runtime,
            search: Arc::new(Search {
                current,
                manifest,
                way,
            }),
            #[cfg(target_os = "linux")]
            running,
        })
    }
}

impl Outside for GitHub {
    fn look(&self) -> LocalFuture<Result<Option<Found>, UpdateError>> {
        let (web, search) = (Arc::clone(&self.web), Arc::clone(&self.search));
        let search = self
            .runtime
            .spawn(async move { search.run(web.as_ref()).await });
        Box::pin(async move { search.await? })
    }

    #[cfg(target_os = "linux")]
    fn install(&self, update: &Stored, moment: Moment) -> Result<Next, InstallError> {
        super::install::appimage::install(&self.running, update, moment)
    }

    #[cfg(windows)]
    fn install(&self, update: &Stored, moment: Moment) -> Result<Next, InstallError> {
        super::install::nsis::install(update, moment)
    }

    /// [`Way::ByHand`] finds nothing to install.
    #[cfg(not(any(target_os = "linux", windows)))]
    fn install(&self, _: &Stored, _: Moment) -> Result<Next, InstallError> {
        Err(std::io::Error::from(std::io::ErrorKind::Unsupported).into())
    }
}

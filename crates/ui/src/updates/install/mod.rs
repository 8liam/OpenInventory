//! Puts a downloaded package in the place of the app that is running.

#[cfg(any(target_os = "linux", all(test, unix)))]
pub mod appimage;
#[cfg(any(windows, test))]
pub mod nsis;

use super::store::CheckError;
use std::io;
use std::path::PathBuf;

/// What the user is doing meanwhile.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Moment {
    /// "Restart now": the new version opens by itself.
    Restart,
    /// The app was closed and stays closed.
    Quit,
}

/// What the app has to do after an install for "Restart now".
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Next {
    /// Only end. The installer waits for that and starts the app.
    Quit,
    /// End and start this file.
    Start(PathBuf),
}

#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error(transparent)]
    Check(#[from] CheckError),
    #[error("cannot install the update: {0}")]
    Io(#[from] io::Error),
}

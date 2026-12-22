//! Where a downloaded package waits, and the check that it is the right one.

use super::config::CACHE_FOLDER;
use super::manifest::{Package, Sha512};
use sha2::{Digest, Sha512 as Hasher};
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const PART: &str = "download.part";
const READ_SIZE: usize = 64 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum CheckError {
    #[error("the file is larger than the {0} bytes the release says")]
    TooLarge(u64),
    #[error("the file has {found} bytes and the release says {expected}")]
    CutOff { found: u64, expected: u64 },
    #[error("the file is not the one of the release: its sha512 differs")]
    Sum,
    #[error("cannot read the file: {0}")]
    Read(#[from] io::Error),
}

/// Compares bytes with what the manifest says of them, as they pass by.
pub struct Checker {
    hasher: Hasher,
    size: u64,
    expected_size: u64,
    expected_sum: Sha512,
}

impl Checker {
    pub fn new(package: &Package) -> Self {
        Self {
            hasher: Hasher::new(),
            size: 0,
            expected_size: package.size,
            expected_sum: package.sha512,
        }
    }

    pub fn add(&mut self, part: &[u8]) -> Result<(), CheckError> {
        self.size += part.len() as u64;
        if self.size > self.expected_size {
            return Err(CheckError::TooLarge(self.expected_size));
        }
        self.hasher.update(part);
        Ok(())
    }

    pub fn finish(self) -> Result<(), CheckError> {
        if self.size != self.expected_size {
            return Err(CheckError::CutOff {
                found: self.size,
                expected: self.expected_size,
            });
        }
        let sum: Sha512 = self.hasher.finalize().into();
        if sum == self.expected_sum {
            Ok(())
        } else {
            Err(CheckError::Sum)
        }
    }
}

/// Reads all of `from`, hands every part to `each`, and fails unless it was the package.
pub fn check(
    package: &Package,
    mut from: impl Read,
    mut each: impl FnMut(&[u8]) -> io::Result<()>,
) -> Result<(), CheckError> {
    let mut checker = Checker::new(package);
    let mut buffer = vec![0; READ_SIZE];
    loop {
        let length = from.read(&mut buffer)?;
        let Some(part) = buffer.get(..length).filter(|part| !part.is_empty()) else {
            return checker.finish();
        };
        checker.add(part)?;
        each(part)?;
    }
}

/// A checked package on the disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stored {
    pub path: PathBuf,
    pub package: Package,
}

impl Stored {
    /// It may have been changed since it was downloaded.
    pub fn check(&self) -> Result<(), CheckError> {
        check(&self.package, File::open(&self.path)?, |_| Ok(()))
    }
}

/// The folder for downloads. What is started from here runs as the user, so on Unix nobody else may
/// enter it. On Windows the user's own `AppData\Local` is closed to others already.
#[derive(Clone, Debug)]
pub struct Store {
    folder: PathBuf,
}

impl Store {
    /// In the user's cache folder, which is the one electron-updater used.
    pub fn of_this_user() -> Option<Self> {
        let absolute = |name| std::env::var_os(name).map(PathBuf::from);
        let caches = if cfg!(windows) {
            absolute("LOCALAPPDATA")
        } else {
            let own = absolute("XDG_CACHE_HOME").filter(|path| path.is_absolute());
            own.or_else(|| Some(std::env::home_dir()?.join(".cache")))
        };
        let caches = caches.filter(|path| path.is_absolute())?;
        Some(Self::new(caches.join(CACHE_FOLDER)))
    }

    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    /// The package, when an earlier check has downloaded it.
    pub fn find(&self, package: &Package) -> Option<Stored> {
        let stored = Stored {
            path: self.folder.join(&package.name),
            package: package.clone(),
        };
        self.close_to_others().ok()?;
        stored.check().ok()?;
        Some(stored)
    }

    /// An empty file to download into. [`Store::keep`] gives it its name.
    pub fn start(&self) -> io::Result<File> {
        let mut builder = DirBuilder::new();
        builder.recursive(true);
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, OWNER_ONLY);
        builder.create(&self.folder)?;
        self.close_to_others()?;
        let path = self.folder.join(PART);
        if let Err(error) = fs::remove_file(&path)
            && error.kind() != io::ErrorKind::NotFound
        {
            return Err(error);
        }
        OpenOptions::new().write(true).create_new(true).open(path)
    }

    /// Takes the finished download in, in place of every other one.
    pub fn keep(&self, package: &Package) -> io::Result<Stored> {
        let path = self.folder.join(&package.name);
        fs::rename(self.folder.join(PART), &path)?;
        self.clear_except(Some(&path));
        Ok(Stored {
            path,
            package: package.clone(),
        })
    }

    /// Removes every download. One that is running stays until the next time.
    pub fn clear(&self) {
        self.clear_except(None);
    }

    fn clear_except(&self, kept: Option<&Path>) {
        let Ok(entries) = fs::read_dir(&self.folder) else {
            return;
        };
        for path in entries.flatten().map(|entry| entry.path()) {
            if Some(path.as_path()) == kept {
                continue;
            }
            // The Electron app had a folder in here. A link is not followed.
            let is_folder = path.symlink_metadata().is_ok_and(|about| about.is_dir());
            let removed = if is_folder {
                fs::remove_dir_all(&path)
            } else {
                fs::remove_file(&path)
            };
            if let Err(error) = removed {
                tracing::debug!(%error, "an old download stays: {}", path.display());
            }
        }
    }

    #[cfg(unix)]
    fn close_to_others(&self) -> io::Result<()> {
        use std::os::unix::fs::PermissionsExt;
        if !fs::symlink_metadata(&self.folder)?.is_dir() {
            return Err(io::ErrorKind::NotADirectory.into());
        }
        // Only the owner can do this, so it also fails in a folder that somebody else has made.
        fs::set_permissions(&self.folder, fs::Permissions::from_mode(OWNER_ONLY))
    }

    #[cfg(not(unix))]
    fn close_to_others(&self) -> io::Result<()> {
        if fs::symlink_metadata(&self.folder)?.is_dir() {
            Ok(())
        } else {
            Err(io::ErrorKind::NotADirectory.into())
        }
    }
}

#[cfg(unix)]
const OWNER_ONLY: u32 = 0o700;

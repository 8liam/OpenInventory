//! The lock Chromium keeps in an app's folder, so that the Electron version and this one never run
//! at the same time. This is the file of `process_singleton_win.cc`, which Electron uses for
//! `requestSingleInstanceLock`.
//!
//! Whoever has `lockfile` open has the folder. Windows deletes it when that process ends, however
//! it ends. The Electron app quits when it cannot open it.

use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;

const LOCK: &str = "lockfile";
const FILE_SHARE_READ: u32 = 1;
const FILE_FLAG_DELETE_ON_CLOSE: u32 = 0x0400_0000;
const ERROR_SHARING_VIOLATION: i32 = 32;

/// The folder is this app's until this is dropped.
pub struct Held {
    _file: File,
}

/// Takes the folder. `None` while the Electron app has it. Started while this app has it, the
/// Electron app tells nobody, so `_started_again` is never called here.
pub fn hold(
    user_data: &Path,
    _started_again: impl Fn() + Send + 'static,
) -> io::Result<Option<Held>> {
    let file = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .share_mode(FILE_SHARE_READ)
        .custom_flags(FILE_FLAG_DELETE_ON_CLOSE)
        .open(user_data.join(LOCK));
    match file {
        Ok(file) => Ok(Some(Held { _file: file })),
        Err(error) if error.raw_os_error() == Some(ERROR_SHARING_VIOLATION) => Ok(None),
        Err(error) => Err(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiet() {}

    #[test]
    fn a_folder_in_use_is_left_alone_until_it_is_free() {
        let folder = tempfile::tempdir().unwrap();
        let theirs = hold(folder.path(), quiet).unwrap().unwrap();
        assert!(hold(folder.path(), quiet).unwrap().is_none());
        drop(theirs);
        assert!(!folder.path().join("lockfile").exists());
        assert!(hold(folder.path(), quiet).unwrap().is_some());
    }

    #[test]
    fn a_folder_that_cannot_be_written_is_an_error() {
        let folder = tempfile::tempdir().unwrap();
        assert!(hold(&folder.path().join("missing"), quiet).is_err());
    }
}

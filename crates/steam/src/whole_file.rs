//! Writing a small file so that it is there whole or not at all.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

const TEMP_SUFFIX: &str = ".tmp";
#[cfg(unix)]
const FILE_MODE: u32 = 0o600;

/// Where the new content of `path` is until it is complete.
pub(crate) fn temp_of(path: &Path) -> PathBuf {
    let mut temp = path.as_os_str().to_owned();
    temp.push(TEMP_SUFFIX);
    temp.into()
}

/// Puts `content` in `path`, for the owner's eyes only. It writes, flushes, then renames, so neither
/// a full disk nor a crash nor a power cut can cut off the only copy. When it fails, the old file is
/// as it was and nothing of the new one is left behind.
pub fn replace(path: &Path, content: &[u8]) -> io::Result<()> {
    let temp = temp_of(path);
    write(&temp, content)
        .and_then(|()| fs::rename(&temp, path))
        .inspect_err(|_| {
            // It may not have come to a file, and what went wrong first is what matters.
            let _ = fs::remove_file(&temp);
        })
}

fn write(path: &Path, content: &[u8]) -> io::Result<()> {
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, FILE_MODE);
    let mut file = options.open(path)?;
    restrict(&file)?;
    file.write_all(content)?;
    file.sync_all()
}

/// The mode above only counts for a new file, not for one an interrupted save left behind.
#[cfg(unix)]
fn restrict(file: &File) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    file.set_permissions(fs::Permissions::from_mode(FILE_MODE))
}

/// Windows has no POSIX permission bits, so there the user's profile folder protects the file.
#[cfg(not(unix))]
fn restrict(_: &File) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_failure_leaves_the_old_file_and_nothing_else() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.json");
        replace(&path, b"old").unwrap();
        // No file can be opened where a folder is.
        fs::create_dir(temp_of(&path)).unwrap();
        replace(&path, b"new").unwrap_err();
        assert_eq!(fs::read(&path).unwrap(), b"old");
        fs::remove_dir(temp_of(&path)).unwrap();
        replace(&path, b"new").unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"new");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_leftover_temp_file_does_not_pass_on_its_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.json");
        let temp = temp_of(&path);
        fs::write(&temp, "old").unwrap();
        fs::set_permissions(&temp, fs::Permissions::from_mode(0o644)).unwrap();
        replace(&path, b"new").unwrap();
        let mode = fs::metadata(path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }
}

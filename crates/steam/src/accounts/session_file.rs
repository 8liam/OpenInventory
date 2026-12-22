use std::fmt;
use std::fs::{self, DirBuilder, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::config::{DIR_MODE, FILE_MODE, TEMP_SUFFIX};

/// One account's login as it is kept on disk. `Debug` hides the token.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SavedSession {
    pub refresh_token: String,
    pub account_name: String,
    pub steam_id: String,
    /// Persona name, cached so it shows immediately after a restart.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub display_name: Option<String>,
}

impl fmt::Debug for SavedSession {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SavedSession")
            .field("steam_id", &self.steam_id)
            .finish_non_exhaustive()
    }
}

/// Owner-read/write only; the refresh token grants access to the Steam account.
#[derive(Debug, Clone)]
pub struct SessionFile {
    path: PathBuf,
    temp: PathBuf,
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Windows has no POSIX permission bits, so there the user's profile folder protects the file.
#[cfg(unix)]
mod private {
    use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt, PermissionsExt};

    use super::{DIR_MODE, DirBuilder, FILE_MODE, File, OpenOptions, fs, io};

    pub(super) fn dir(builder: &mut DirBuilder) {
        builder.mode(DIR_MODE);
    }

    pub(super) fn open(options: &mut OpenOptions) {
        options.mode(FILE_MODE);
    }

    /// The mode above only counts for a new file, not for one an interrupted save left behind.
    pub(super) fn restrict(file: &File) -> io::Result<()> {
        file.set_permissions(fs::Permissions::from_mode(FILE_MODE))
    }
}

#[cfg(not(unix))]
mod private {
    use super::{DirBuilder, File, OpenOptions, io};

    pub(super) fn dir(_: &mut DirBuilder) {}
    pub(super) fn open(_: &mut OpenOptions) {}
    pub(super) fn restrict(_: &File) -> io::Result<()> {
        Ok(())
    }
}

impl SessionFile {
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        let mut temp = path.clone().into_os_string();
        temp.push(TEMP_SUFFIX);
        Self {
            path,
            temp: temp.into(),
        }
    }

    /// `None` when there is no file or no usable login in it.
    #[must_use]
    pub fn load(&self) -> Option<SavedSession> {
        serde_json::from_slice(&fs::read(&self.path).ok()?).ok()
    }

    pub fn save(&self, session: &SavedSession) -> io::Result<()> {
        if let Some(parent) = self.path.parent() {
            let mut builder = DirBuilder::new();
            builder.recursive(true);
            private::dir(&mut builder);
            builder.create(parent)?;
        }
        // Write, flush, then rename, so neither a crash nor a power cut can truncate the only
        // copy of the token.
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        private::open(&mut options);
        let mut file = options.open(&self.temp)?;
        private::restrict(&file)?;
        file.write_all(&serde_json::to_vec(session)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&self.temp, &self.path)
    }

    pub fn clear(&self) -> io::Result<()> {
        remove_if_present(&self.path)?;
        // A crash between write and rename leaves the token in the temp file; sign-out must
        // remove it too.
        remove_if_present(&self.temp)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session() -> SavedSession {
        SavedSession {
            refresh_token: "t".into(),
            account_name: "a".into(),
            steam_id: "1".into(),
            display_name: None,
        }
    }

    fn names(dir: &Path) -> Vec<String> {
        let entries = fs::read_dir(dir).unwrap();
        entries
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect()
    }

    #[test]
    fn save_round_trips_stays_owner_only_and_leaves_no_temp_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("nested/session.json");
        let file = SessionFile::new(path.clone());
        file.save(&session()).unwrap();
        let second = SavedSession {
            refresh_token: "t2".into(),
            ..session()
        };
        file.save(&second).unwrap();
        assert_eq!(file.load(), Some(second));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |path: &Path| fs::metadata(path).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode(&path), 0o600);
            assert_eq!(mode(path.parent().unwrap()), 0o700);
        }
        assert_eq!(names(path.parent().unwrap()), ["session.json"]);
        file.clear().unwrap();
        assert_eq!(file.load(), None);
    }

    /// The exact text the Node app writes, with and without the name it adds later.
    #[test]
    fn the_file_is_what_the_node_app_writes() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.json");
        let file = SessionFile::new(path.clone());
        file.save(&session()).unwrap();
        assert_eq!(
            fs::read_to_string(&path).unwrap(),
            r#"{"refreshToken":"t","accountName":"a","steamId":"1"}"#
        );
        let named = SavedSession {
            display_name: Some("Me".into()),
            ..session()
        };
        file.save(&named).unwrap();
        let written = r#"{"refreshToken":"t","accountName":"a","steamId":"1","displayName":"Me"}"#;
        assert_eq!(fs::read_to_string(&path).unwrap(), written);
        assert_eq!(file.load(), Some(named));
    }

    #[test]
    fn sign_out_also_removes_a_token_left_in_the_temp_file_by_an_interrupted_save() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("session.json.tmp"), "token").unwrap();
        let file = SessionFile::new(dir.path().join("session.json"));
        file.clear().unwrap();
        assert!(names(dir.path()).is_empty());
    }

    #[cfg(unix)]
    #[test]
    fn a_leftover_temp_file_does_not_pass_on_its_permissions() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let temp = dir.path().join("session.json.tmp");
        fs::write(&temp, "old").unwrap();
        fs::set_permissions(&temp, fs::Permissions::from_mode(0o644)).unwrap();
        let path = dir.path().join("session.json");
        SessionFile::new(path.clone()).save(&session()).unwrap();
        let mode = fs::metadata(path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
    }

    #[test]
    fn debug_output_hides_the_token() {
        let secret = SavedSession {
            refresh_token: "hunter2".into(),
            ..session()
        };
        assert!(!format!("{secret:?}").contains("hunter2"));
    }
}

use std::fmt;
use std::fs::{self, DirBuilder};
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[cfg(unix)]
use super::config::DIR_MODE;
use crate::whole_file;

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

fn private_dir(builder: &mut DirBuilder) {
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(builder, DIR_MODE);
    // Windows has no POSIX permission bits, so there the user's profile folder protects it.
    #[cfg(not(unix))]
    let _ = builder;
}

impl SessionFile {
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self {
            temp: whole_file::temp_of(&path),
            path,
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
            private_dir(&mut builder);
            builder.create(parent)?;
        }
        whole_file::replace(&self.path, &serde_json::to_vec(session)?)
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

    #[test]
    fn a_save_that_fails_leaves_no_token_behind() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("session.json");
        // Nothing can be renamed onto a folder.
        fs::create_dir(&path).unwrap();
        SessionFile::new(path).save(&session()).unwrap_err();
        assert_eq!(names(dir.path()), ["session.json"]);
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

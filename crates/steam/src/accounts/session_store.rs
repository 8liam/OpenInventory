use std::path::PathBuf;
use std::{fs, io};

use oi_core::accounts::types::is_steam_id;

use super::config::{LEGACY_SESSION_FILE, SESSION_EXTENSION, SESSIONS_DIR};
use super::{SavedSession, SessionFile};

#[derive(Debug, thiserror::Error)]
pub enum SessionStoreError {
    #[error("Invalid SteamID: {0}")]
    InvalidSteamId(String),
    #[error(transparent)]
    Io(#[from] io::Error),
}

/// One session file per account (`sessions/<steamId>.json`), so accounts never share a token.
#[derive(Debug, Clone)]
pub struct SessionStore {
    data_dir: PathBuf,
}

impl SessionStore {
    #[must_use]
    pub fn new(data_dir: impl Into<PathBuf>) -> Self {
        Self {
            data_dir: data_dir.into(),
        }
    }

    pub fn for_account(&self, steam_id: &str) -> Result<SessionFile, SessionStoreError> {
        if !is_steam_id(steam_id) {
            return Err(SessionStoreError::InvalidSteamId(steam_id.to_owned()));
        }
        let name = format!("{steam_id}{SESSION_EXTENSION}");
        Ok(SessionFile::new(
            self.data_dir.join(SESSIONS_DIR).join(name),
        ))
    }

    /// Every account that has a usable saved login, sorted by SteamID.
    pub fn list_saved(&self) -> Result<Vec<SavedSession>, SessionStoreError> {
        let entries = match fs::read_dir(self.data_dir.join(SESSIONS_DIR)) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            entries => entries?,
        };
        let mut names = Vec::new();
        for entry in entries {
            names.extend(entry?.file_name().into_string());
        }
        names.sort_unstable();
        let mut saved = Vec::new();
        for name in names {
            let Some(steam_id) = name.strip_suffix(SESSION_EXTENSION) else {
                continue;
            };
            if !is_steam_id(steam_id) {
                continue;
            }
            let session = self.for_account(steam_id)?.load();
            saved.extend(session.filter(|session| session.steam_id == steam_id));
        }
        Ok(saved)
    }

    /// Moves the single-account `session.json` into `sessions/`. The new file is written (and
    /// flushed) before the old one is removed, so a crash never leaves no copy.
    /// Returns the migrated session, if there was one.
    pub fn migrate_legacy(&self) -> Result<Option<SavedSession>, SessionStoreError> {
        let legacy = SessionFile::new(self.data_dir.join(LEGACY_SESSION_FILE));
        let Some(session) = legacy
            .load()
            .filter(|session| is_steam_id(&session.steam_id))
        else {
            return Ok(None);
        };
        let target = self.for_account(&session.steam_id)?;
        if target.load().is_none() {
            target.save(&session)?;
        }
        legacy.clear()?;
        Ok(Some(session))
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use tempfile::TempDir;

    use super::*;

    fn first() -> SavedSession {
        SavedSession {
            refresh_token: "t1".into(),
            account_name: "one".into(),
            steam_id: "76561190000000001".into(),
            display_name: None,
        }
    }

    fn second() -> SavedSession {
        SavedSession {
            refresh_token: "t2".into(),
            account_name: "two".into(),
            steam_id: "76561190000000002".into(),
            display_name: None,
        }
    }

    fn store() -> (TempDir, SessionStore) {
        let dir = tempfile::tempdir().unwrap();
        let store = SessionStore::new(dir.path());
        (dir, store)
    }

    fn file(store: &SessionStore, session: &SavedSession) -> SessionFile {
        store.for_account(&session.steam_id).unwrap()
    }

    fn saved_ids(store: &SessionStore) -> Vec<String> {
        let saved = store.list_saved().unwrap();
        saved.into_iter().map(|session| session.steam_id).collect()
    }

    fn write_legacy(dir: &Path, session: &SavedSession) {
        let json = serde_json::to_string(session).unwrap();
        fs::write(dir.join("session.json"), json).unwrap();
    }

    #[test]
    fn each_account_keeps_its_own_session_file() {
        let (_dir, store) = store();
        assert!(saved_ids(&store).is_empty());
        file(&store, &second()).save(&second()).unwrap();
        file(&store, &first()).save(&first()).unwrap();
        assert_eq!(file(&store, &first()).load(), Some(first()));
        assert_eq!(
            saved_ids(&store),
            ["76561190000000001", "76561190000000002"]
        );
        file(&store, &first()).clear().unwrap();
        assert_eq!(saved_ids(&store), ["76561190000000002"]);
    }

    #[test]
    fn an_id_that_is_not_17_digits_cannot_escape_the_sessions_directory() {
        let (_dir, store) = store();
        let error = store.for_account("../session").unwrap_err();
        assert_eq!(error.to_string(), "Invalid SteamID: ../session");
    }

    #[test]
    fn a_file_whose_content_names_another_account_is_ignored() {
        let (_dir, store) = store();
        file(&store, &first()).save(&second()).unwrap();
        assert!(saved_ids(&store).is_empty());
    }

    #[test]
    fn the_legacy_file_moves_into_sessions_and_is_removed() {
        let (dir, store) = store();
        write_legacy(dir.path(), &first());
        assert_eq!(store.migrate_legacy().unwrap(), Some(first()));
        assert!(!dir.path().join("session.json").exists());
        let moved = dir.path().join("sessions/76561190000000001.json");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&moved).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        assert!(moved.exists());
        assert_eq!(file(&store, &first()).load(), Some(first()));
        assert_eq!(store.migrate_legacy().unwrap(), None);
    }

    #[test]
    fn migration_never_overwrites_a_newer_per_account_session() {
        let (dir, store) = store();
        let newer = SavedSession {
            refresh_token: "newer".into(),
            ..first()
        };
        file(&store, &first()).save(&newer).unwrap();
        write_legacy(dir.path(), &first());
        store.migrate_legacy().unwrap();
        assert_eq!(file(&store, &first()).load(), Some(newer));
    }

    #[test]
    fn an_unreadable_legacy_file_is_left_alone() {
        let (dir, store) = store();
        fs::write(dir.path().join("session.json"), "{not json").unwrap();
        assert_eq!(store.migrate_legacy().unwrap(), None);
        assert!(dir.path().join("session.json").exists());
    }
}

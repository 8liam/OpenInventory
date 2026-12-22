//! What the React app keeps in `localStorage`, under the same keys, in a file of the data directory.

use crate::electron::storage;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Set once the Electron app's values are here, in the same file as the values. So both are saved
/// or neither is, and a damaged file gets the values again.
const IMPORTED_KEY: &str = "openinventory:electron-import";
const IMPORTED: &str = "done";

pub struct StoredSettings {
    file: PathBuf,
    values: RefCell<BTreeMap<String, String>>,
}

impl StoredSettings {
    /// A file that is missing or damaged counts as empty: nothing in it is worth not starting.
    pub fn open(file: PathBuf) -> Self {
        let values = std::fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        Self {
            file,
            values: RefCell::new(values),
        }
    }

    pub fn read(&self, key: &str) -> Option<String> {
        self.values.borrow().get(key).cloned()
    }

    pub fn write(&self, key: &str, value: &str) {
        self.values
            .borrow_mut()
            .insert(key.to_owned(), value.to_owned());
        self.save();
    }

    pub fn remove(&self, key: &str) {
        if self.values.borrow_mut().remove(key).is_some() {
            self.save();
        }
    }

    /// Copies what the Electron app stored in `user_data`, once. A value that is here already
    /// stays, because the user chose it later. When the old values cannot be read the app starts
    /// without them, and the next start tries again.
    pub fn bring_over(&self, user_data: &Path) {
        if self.read(IMPORTED_KEY).is_some() {
            return;
        }
        let entries = match storage::read(user_data) {
            Ok(Some(entries)) => entries,
            Ok(None) => return,
            Err(error) => {
                tracing::warn!(%error, "[desktop] could not bring the old settings over");
                return;
            }
        };
        tracing::info!(
            found = entries.len(),
            "[desktop] brought the old settings over"
        );
        {
            let mut values = self.values.borrow_mut();
            for (key, value) in entries {
                values.entry(key).or_insert(value);
            }
            values.insert(IMPORTED_KEY.to_owned(), IMPORTED.to_owned());
        }
        self.save();
    }

    fn save(&self) {
        let written = serde_json::to_string_pretty(&*self.values.borrow())
            .map_err(std::io::Error::from)
            .and_then(|text| std::fs::write(&self.file, text));
        if let Err(error) = written {
            tracing::warn!(%error, "a setting was not saved");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::StoredSettings;
    use crate::electron::storage::tests::{damage, store};
    use std::path::Path;
    use tempfile::TempDir;

    const SETTINGS: &str = "openinventory:settings";
    const VIEW: &str = "openinventory.itemView";
    const OLD: [(&str, &str); 2] = [(SETTINGS, "old"), (VIEW, "grid")];

    /// The Electron app's folder with a file for this app's settings in it.
    fn moving() -> (TempDir, impl Fn() -> StoredSettings) {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("app-settings.json");
        (folder, move || StoredSettings::open(file.clone()))
    }

    fn after_import(open: &impl Fn() -> StoredSettings, user_data: &Path) -> [Option<String>; 2] {
        open().bring_over(user_data);
        let stored = open();
        [stored.read(SETTINGS), stored.read(VIEW)]
    }

    fn both(settings: &str, view: &str) -> [Option<String>; 2] {
        [settings, view].map(|value| Some(value.to_owned()))
    }

    #[test]
    fn the_old_settings_come_over_once() {
        let (folder, open) = moving();
        store(folder.path(), &OLD);
        assert_eq!(after_import(&open, folder.path()), both("old", "grid"));
        open().write(SETTINGS, "new");
        open().remove(VIEW);
        let kept = [Some("new".to_owned()), None];
        assert_eq!(after_import(&open, folder.path()), kept);
    }

    #[test]
    fn what_was_chosen_in_this_app_wins() {
        let (folder, open) = moving();
        store(folder.path(), &OLD);
        open().write(SETTINGS, "new");
        assert_eq!(after_import(&open, folder.path()), both("new", "grid"));
    }

    #[test]
    fn an_import_that_failed_is_tried_again() {
        let (folder, open) = moving();
        assert_eq!(after_import(&open, folder.path()), [None, None]);
        store(folder.path(), &OLD);
        let current = folder.path().join("Local Storage/leveldb/CURRENT");
        let intact = std::fs::read(&current).unwrap();
        damage(folder.path());
        assert_eq!(after_import(&open, folder.path()), [None, None]);
        std::fs::write(current, intact).unwrap();
        assert_eq!(after_import(&open, folder.path()), both("old", "grid"));
    }

    #[cfg(unix)]
    #[test]
    fn a_locked_store_is_tried_again() {
        use std::fs::{Permissions, set_permissions};
        use std::os::unix::fs::PermissionsExt;
        let (folder, open) = moving();
        store(folder.path(), &OLD);
        let database = folder.path().join("Local Storage/leveldb");
        set_permissions(&database, Permissions::from_mode(0o000)).unwrap();
        assert_eq!(after_import(&open, folder.path()), [None, None]);
        set_permissions(&database, Permissions::from_mode(0o700)).unwrap();
        assert_eq!(after_import(&open, folder.path()), both("old", "grid"));
    }

    /// As the Electron app and a virus scanner hold them.
    #[cfg(windows)]
    #[test]
    fn a_locked_store_is_tried_again() {
        use std::fs::OpenOptions;
        use std::os::windows::fs::OpenOptionsExt;
        let (folder, open) = moving();
        store(folder.path(), &OLD);
        let current = folder.path().join("Local Storage/leveldb/CURRENT");
        let holder = OpenOptions::new().read(true).share_mode(0).open(current);
        assert_eq!(after_import(&open, folder.path()), [None, None]);
        drop(holder.unwrap());
        assert_eq!(after_import(&open, folder.path()), both("old", "grid"));
    }

    #[test]
    fn a_value_is_there_after_a_restart_and_a_damaged_file_is_empty() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("settings.json");
        StoredSettings::open(file.clone()).write("a", "1");
        assert_eq!(
            StoredSettings::open(file.clone()).read("a").as_deref(),
            Some("1")
        );
        StoredSettings::open(file.clone()).remove("a");
        assert_eq!(StoredSettings::open(file.clone()).read("a"), None);
        std::fs::write(&file, "{nope").unwrap();
        assert_eq!(StoredSettings::open(file).read("a"), None);
    }
}

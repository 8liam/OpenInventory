//! What the React app keeps in `localStorage`, under the same keys, in a file of the data directory.

use crate::electron::storage;
use oi_server::whole_file;
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};

/// Set once the Electron app's values are here, in the same file as the values. So both are saved
/// or neither is.
const IMPORTED_KEY: &str = "openinventory:electron-import";
const IMPORTED: &str = "done";

/// What a file that cannot be read is called from then on. A second one gets a number.
const DAMAGED_SUFFIX: &str = ".damaged";

pub struct StoredSettings {
    file: PathBuf,
    /// The file is damaged and still in its place, so nothing may be written there.
    in_the_way: Cell<bool>,
    values: RefCell<BTreeMap<String, String>>,
}

impl StoredSettings {
    /// A file that is missing or damaged counts as empty: nothing in it is worth not starting. A
    /// damaged one is kept beside the new one.
    pub fn open(file: PathBuf) -> Self {
        let read = read(&file);
        let stored = Self {
            file,
            in_the_way: Cell::new(read.is_err()),
            values: RefCell::default(),
        };
        match read {
            Ok(values) => {
                stored.values.replace(values);
            }
            Err(error) => {
                tracing::warn!(%error, "[desktop] the stored settings are damaged");
                stored.set_aside();
            }
        }
        // What was in it came after the Electron app's values, so those must not take its place.
        if stored.in_the_way.get() || beside(&stored.file, 0).exists() {
            let mut values = stored.values.borrow_mut();
            values.insert(IMPORTED_KEY.to_owned(), IMPORTED.to_owned());
        }
        stored
    }

    /// Gives the damaged file another name.
    fn set_aside(&self) {
        let mut names = (0..).map(|number| beside(&self.file, number));
        let Some(aside) = names.find(|name| !name.exists()) else {
            return;
        };
        match std::fs::rename(&self.file, &aside) {
            Ok(()) => {
                self.in_the_way.set(false);
                tracing::warn!("[desktop] kept the damaged settings as {}", aside.display());
            }
            Err(error) => tracing::warn!(%error, "[desktop] could not keep the damaged settings"),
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
        if self.in_the_way.get() {
            self.set_aside();
        }
        if self.in_the_way.get() {
            return;
        }
        let written = serde_json::to_vec_pretty(&*self.values.borrow())
            .map_err(io::Error::from)
            .and_then(|text| whole_file::replace(&self.file, &text));
        if let Err(error) = written {
            tracing::warn!(%error, "a setting was not saved");
        }
    }
}

fn read(file: &Path) -> io::Result<BTreeMap<String, String>> {
    match std::fs::read(file) {
        Ok(text) => Ok(serde_json::from_slice(&text)?),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(BTreeMap::new()),
        Err(error) => Err(error),
    }
}

/// The name for the damaged file with this number, in the same folder.
fn beside(file: &Path, number: u32) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(DAMAGED_SUFFIX);
    if number > 0 {
        name.push(format!("-{number}"));
    }
    name.into()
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
    fn a_save_that_fails_leaves_the_settings_as_they_were() {
        let (folder, open) = moving();
        open().write(SETTINGS, "old");
        // The new content cannot be written where a folder is.
        let blocked = folder.path().join("app-settings.json.tmp");
        std::fs::create_dir(&blocked).unwrap();
        let app = open();
        app.write(SETTINGS, "new");
        assert_eq!(open().read(SETTINGS).as_deref(), Some("old"));
        std::fs::remove_dir(blocked).unwrap();
        app.write(VIEW, "list");
        assert_eq!(open().read(SETTINGS).as_deref(), Some("new"));
        assert_eq!(open().read(VIEW).as_deref(), Some("list"));
    }

    #[test]
    fn a_damaged_file_is_kept_and_the_old_settings_do_not_take_its_place() {
        let (folder, open) = moving();
        store(folder.path(), &OLD);
        assert_eq!(after_import(&open, folder.path()), both("old", "grid"));
        open().write(SETTINGS, "new");
        let file = folder.path().join("app-settings.json");
        let whole = std::fs::read(&file).unwrap();
        let half = &whole[..whole.len() / 2];
        std::fs::write(&file, half).unwrap();

        // Also when nothing is stored before the next start.
        for _ in 0..2 {
            assert_eq!(after_import(&open, folder.path()), [None, None]);
        }
        open().write(SETTINGS, "newer");
        let kept = folder.path().join("app-settings.json.damaged");
        assert_eq!(std::fs::read(&kept).unwrap(), half);
        assert_eq!(
            after_import(&open, folder.path()),
            [Some("newer".to_owned()), None]
        );

        // The next one does not take the place of the first.
        std::fs::write(&file, "{nope").unwrap();
        open().write(VIEW, "list");
        assert_eq!(std::fs::read(&kept).unwrap(), half);
        let second = folder.path().join("app-settings.json.damaged-1");
        assert_eq!(std::fs::read(second).unwrap(), b"{nope");
        assert_eq!(open().read(VIEW).as_deref(), Some("list"));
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

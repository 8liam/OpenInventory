//! What the React app keeps in `localStorage`, under the same keys, in a file of the data directory.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::PathBuf;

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

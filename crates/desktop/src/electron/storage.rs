//! Carries the page's localStorage over from the Electron app, once.
//!
//! It was in Chromium's LevelDB, inside the app's own folder. The system's webview keeps its own
//! and cannot see that one, so the settings are read here and handed to the page before it starts.

use std::path::{Path, PathBuf};
use std::{fs, io, thread};

use rusty_leveldb::{DB, LdbIterator, Options, Status};
use tempfile::TempDir;

/// Where Chromium keeps the database, inside the app's folder.
const DATABASE: [&str; 2] = ["Local Storage", "leveldb"];
/// Locked while the Electron app runs, and of no use to a copy.
const LOCK_FILE: &str = "LOCK";
/// Made once the page has the settings, so that they are only ever handed over once.
const DONE_FILE: &str = "electron-storage-imported";

/// Chromium writes a value's key as `_<origin>\0<key>`.
const ORIGIN_START: u8 = b'_';
const ORIGIN_END: u8 = 0;

/// The first byte of every key and value says how the rest is written.
mod encoding {
    pub const UTF_16: u8 = 0;
    pub const LATIN_1: u8 = 1;
}

#[derive(Debug, thiserror::Error)]
enum ImportError {
    #[error("the files could not be copied: {0}")]
    Copy(#[from] io::Error),
    #[error("the database could not be read: {0}")]
    Database(#[from] Status),
    #[error("reading the database crashed")]
    Crashed,
    #[error("the settings could not be written as a script: {0}")]
    Script(#[from] serde_json::Error),
}

type Entries = Vec<(String, String)>;

fn decode(bytes: &[u8]) -> Option<String> {
    let (written_as, text) = bytes.split_first()?;
    match *written_as {
        encoding::LATIN_1 => Some(text.iter().copied().map(char::from).collect()),
        encoding::UTF_16 => {
            let units = text.chunks(2).map(|unit| match *unit {
                [low, high] => Some(u16::from_le_bytes([low, high])),
                _ => None,
            });
            String::from_utf16(&units.collect::<Option<Vec<_>>>()?).ok()
        }
        _ => None,
    }
}

/// Opening a LevelDB rewrites it, so a copy is opened and the Electron app's own stays as it was.
fn copy(database: &Path) -> io::Result<TempDir> {
    let folder = tempfile::tempdir()?;
    for entry in fs::read_dir(database)? {
        let entry = entry?;
        if entry.file_name() != LOCK_FILE && entry.file_type()?.is_file() {
            fs::copy(entry.path(), folder.path().join(entry.file_name()))?;
        }
    }
    Ok(folder)
}

fn entries_of(database: &Path, origin: &str) -> Result<Entries, ImportError> {
    let copied = copy(database)?;
    let options = Options {
        create_if_missing: false,
        ..Options::default()
    };
    let mut database = DB::open(copied.path(), options)?;
    let mut prefix = vec![ORIGIN_START];
    prefix.extend(origin.as_bytes());
    prefix.push(ORIGIN_END);

    let mut entries = Entries::new();
    let mut records = database.new_iter()?;
    while let Some((key, value)) = records.next() {
        let Some(key) = key.strip_prefix(&prefix[..]) else {
            continue;
        };
        if let (Some(key), Some(value)) = (decode(key), decode(&value)) {
            entries.push((key, value));
        }
    }
    database.close()?;
    Ok(entries)
}

/// Runs before the page's own scripts. What the page has already stored here wins.
fn script(origin: &str, entries: &Entries) -> Result<String, ImportError> {
    let (origin, entries) = (
        serde_json::to_string(origin)?,
        serde_json::to_string(entries)?,
    );
    Ok(format!(
        "if (location.origin === {origin}) {{
          for (const [key, value] of {entries}) {{
            if (localStorage.getItem(key) === null) localStorage.setItem(key, value);
          }}
        }}"
    ))
}

/// Settings on their way to the page.
#[derive(Debug)]
pub struct Import {
    pub script: String,
    done_file: PathBuf,
}

impl Import {
    /// What the Electron app stored for `origin`, unless it was handed over before or there is
    /// nothing to read. A failure is logged and never keeps the app from starting.
    pub fn pending(user_data: &Path, origin: &str) -> Option<Self> {
        let done_file = user_data.join(DONE_FILE);
        let database: PathBuf = [user_data]
            .into_iter()
            .chain(DATABASE.map(Path::new))
            .collect();
        if done_file.exists() || !database.is_dir() {
            return None;
        }
        let script = {
            let origin = origin.to_owned();
            // On its own thread, because the reader panics on some damaged files.
            let read = thread::spawn(move || script(&origin, &entries_of(&database, &origin)?));
            read.join().unwrap_or(Err(ImportError::Crashed))
        };
        match script {
            Ok(script) => Some(Self { script, done_file }),
            Err(error) => {
                tracing::warn!(%error, "[desktop] could not bring the old settings over");
                None
            }
        }
    }

    /// The page has them.
    pub fn finish(self) {
        if let Err(error) = fs::write(&self.done_file, "") {
            tracing::warn!(%error, "[desktop] could not note that the settings were brought over");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ORIGIN: &str = "http://127.0.0.1:41740";

    fn latin_1(text: &str) -> Vec<u8> {
        [&[1], text.as_bytes()].concat()
    }

    fn utf_16(text: &str) -> Vec<u8> {
        let units = text.encode_utf16().flat_map(u16::to_le_bytes);
        [0].into_iter().chain(units).collect()
    }

    fn key(origin: &str, name: &str) -> Vec<u8> {
        [b"_", origin.as_bytes(), b"\0", &latin_1(name)[..]].concat()
    }

    /// An app folder with a database holding these records. CI also imports from one the released
    /// Electron app wrote (see `desktop.yml`).
    fn app_folder(records: &[(Vec<u8>, Vec<u8>)]) -> TempDir {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("Local Storage").join("leveldb");
        fs::create_dir_all(&path).unwrap();
        let mut database = DB::open(&path, Options::default()).unwrap();
        for (key, value) in records {
            database.put(key, value).unwrap();
        }
        database.flush().unwrap();
        database.close().unwrap();
        folder
    }

    fn read(folder: &TempDir) -> Entries {
        let path = folder.path().join("Local Storage").join("leveldb");
        entries_of(&path, ORIGIN).unwrap()
    }

    #[test]
    fn only_the_apps_own_origin_is_read() {
        let folder = app_folder(&[
            (b"VERSION".to_vec(), b"1".to_vec()),
            (
                b"META:http://127.0.0.1:41740".to_vec(),
                vec![8, 128, 200, 1],
            ),
            (
                key(ORIGIN, "openinventory:settings"),
                latin_1(r#"{"currency":"AUD"}"#),
            ),
            (key(ORIGIN, "openinventory.itemView"), utf_16("gr\u{ef}d ☢")),
            (key("http://127.0.0.1:4174", "other-port"), latin_1("no")),
            (key("http://127.0.0.1:417400", "longer-port"), latin_1("no")),
        ]);
        let expected = [
            ("openinventory.itemView", "gr\u{ef}d ☢"),
            ("openinventory:settings", r#"{"currency":"AUD"}"#),
        ];
        assert_eq!(
            read(&folder),
            expected.map(|(key, value)| (key.to_owned(), value.to_owned()))
        );
    }

    #[test]
    fn text_is_latin_1_or_utf_16() {
        assert_eq!(decode(&[1, b'a', 0xe9]).as_deref(), Some("aé"));
        assert_eq!(decode(&[0, 0x22, 0x26]).as_deref(), Some("☢"));
        assert_eq!(decode(&[1]).as_deref(), Some(""));
        for damaged in [&[][..], &[2, b'a'], &[0, 0x22], &[0, 0x00, 0xd8]] {
            assert_eq!(decode(damaged), None, "{damaged:?}");
        }
    }

    #[test]
    fn the_electron_apps_files_are_left_alone() {
        let folder = app_folder(&[(key(ORIGIN, "a"), latin_1("b"))]);
        let database = folder.path().join("Local Storage").join("leveldb");
        let contents = || {
            let mut files: Vec<_> = fs::read_dir(&database)
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .map(|path| (path.clone(), fs::read(path).unwrap()))
                .collect();
            files.sort();
            files
        };
        let before = contents();
        assert_eq!(read(&folder).len(), 1);
        assert_eq!(contents(), before);
    }

    #[test]
    fn settings_are_handed_over_once() {
        let folder = app_folder(&[(key(ORIGIN, "a\"b"), latin_1("it's </script>"))]);
        let import = Import::pending(folder.path(), ORIGIN).unwrap();
        assert!(import.script.contains(r#"[["a\"b","it's </script>"]]"#));
        assert!(import.script.contains(r#""http://127.0.0.1:41740""#));
        // Not yet: the page may never have opened.
        assert!(Import::pending(folder.path(), ORIGIN).is_some());
        import.finish();
        assert!(Import::pending(folder.path(), ORIGIN).is_none());
    }

    #[test]
    fn a_new_user_and_a_damaged_database_import_nothing() {
        let empty = tempfile::tempdir().unwrap();
        assert!(Import::pending(empty.path(), ORIGIN).is_none());
        let folder = app_folder(&[(key(ORIGIN, "a"), latin_1("b"))]);
        let current = folder.path().join("Local Storage/leveldb/CURRENT");
        fs::write(current, "MANIFEST-nonsense\n").unwrap();
        assert!(Import::pending(folder.path(), ORIGIN).is_none());
    }
}

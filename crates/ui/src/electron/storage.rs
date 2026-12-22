//! Reads what the React app kept in `localStorage` out of the Electron app's folder.
//!
//! Chromium has it in a LevelDB, one record for each key. It belongs to an address with a port in
//! it, which `electron/server-port.ts` saved. Nothing here writes to that folder.

use std::path::Path;
use std::{fs, io, thread};

use oi_core::accounts::config::SELECTED_ACCOUNT_STORAGE_KEY;
use oi_core::items::view_mode::VIEW_MODE_STORAGE_KEY;
use oi_core::organiser::config::ORGANISER_STORAGE_KEY;
use oi_core::organiser::rules::rules_storage_key;
use oi_core::settings::config::SETTINGS_STORAGE_KEY;
use rusty_leveldb::{DB, LdbIterator, Options, Status};
use serde::Deserialize;
use tempfile::TempDir;

/// Where Chromium keeps the database, inside the app's folder.
const DATABASE: [&str; 2] = ["Local Storage", "leveldb"];
/// Locked while the Electron app runs, and of no use to a copy.
const LOCK_FILE: &str = "LOCK";
const PORT_FILE: &str = "server-port.json";
/// `SERVER_PORT.min` in `electron.config.ts`. The Electron app ignores a lower one too.
const LOWEST_PORT: u16 = 1024;

/// Chromium writes a value's key as `_<origin>\0<key>`.
const ORIGIN_START: u8 = b'_';
const ORIGIN_END: u8 = 0;
/// In every database Chromium has written to.
const VERSION_KEY: &[u8] = b"VERSION";
/// With the origin after it, for every origin that has something stored.
const META_START: &[u8] = b"META:";

/// The first byte of every key and value says how the rest is written.
mod encoding {
    pub const UTF_16: u8 = 0;
    pub const LATIN_1: u8 = 1;
}

#[derive(Debug, thiserror::Error)]
pub enum StorageError {
    #[error("the port it was stored under is not known: {0}")]
    Port(io::Error),
    #[error("the files could not be copied: {0}")]
    Copy(#[from] io::Error),
    #[error("the database could not be read: {0}")]
    Database(#[from] Status),
    #[error("the database is damaged")]
    Damaged,
}

pub type Entries = Vec<(String, String)>;

#[derive(Deserialize)]
struct SavedPort {
    port: u16,
}

/// Everything the React app stores, which is everything this app reads.
fn is_known(key: &str) -> bool {
    const KEYS: [&str; 4] = [
        SETTINGS_STORAGE_KEY,
        SELECTED_ACCOUNT_STORAGE_KEY,
        VIEW_MODE_STORAGE_KEY,
        // From before the rules belonged to an account. They still get adopted.
        ORGANISER_STORAGE_KEY,
    ];
    KEYS.contains(&key) || key.starts_with(&rules_storage_key(""))
}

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

fn entries_of(database: &Path, origin: &str) -> Result<Entries, StorageError> {
    let copied = copy(database)?;
    let options = Options {
        create_if_missing: false,
        ..Options::default()
    };
    let mut database = DB::open(copied.path(), options)?;
    let meta = [META_START, origin.as_bytes()].concat();
    let prefix = [&[ORIGIN_START], origin.as_bytes(), &[ORIGIN_END]].concat();

    let mut entries = Entries::new();
    let (mut has_version, mut has_meta, mut has_records) = (false, false, false);
    let mut records = database.new_iter()?;
    while let Some((key, value)) = records.next() {
        has_version |= key == VERSION_KEY;
        has_meta |= key == meta;
        let Some(key) = key.strip_prefix(&prefix[..]) else {
            continue;
        };
        has_records = true;
        let key = decode(key).ok_or(StorageError::Damaged)?;
        if is_known(&key) {
            entries.push((key, decode(&value).ok_or(StorageError::Damaged)?));
        }
    }
    database.close()?;
    // The reader passes over a damaged part in silence, and what was in it would be lost for good.
    if has_version && has_meta == has_records {
        Ok(entries)
    } else {
        Err(StorageError::Damaged)
    }
}

fn origin(user_data: &Path) -> io::Result<String> {
    let saved = fs::read(user_data.join(PORT_FILE))?;
    let SavedPort { port } = serde_json::from_slice(&saved)?;
    if port < LOWEST_PORT {
        return Err(io::Error::other("the saved port is not one of the app's"));
    }
    Ok(format!("http://127.0.0.1:{port}"))
}

/// What the Electron app stored. `None` when it never stored anything on this computer. The
/// Electron app must not be running.
pub fn read(user_data: &Path) -> Result<Option<Entries>, StorageError> {
    let database = user_data.join(DATABASE.iter().collect::<std::path::PathBuf>());
    if !database.is_dir() {
        return Ok(None);
    }
    let origin = origin(user_data).map_err(StorageError::Port)?;
    // On its own thread, because the reader panics on some damaged files.
    let read = thread::spawn(move || entries_of(&database, &origin));
    read.join().unwrap_or(Err(StorageError::Damaged)).map(Some)
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::path::PathBuf;

    const PORT: u16 = 41740;
    const ORIGIN: &str = "http://127.0.0.1:41740";

    type Records = Vec<(Vec<u8>, Vec<u8>)>;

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

    fn version() -> (Vec<u8>, Vec<u8>) {
        (b"VERSION".to_vec(), b"1".to_vec())
    }

    fn meta() -> (Vec<u8>, Vec<u8>) {
        let key = b"META:http://127.0.0.1:41740".to_vec();
        (key, vec![8, 128, 200, 1])
    }

    fn leveldb(user_data: &Path) -> PathBuf {
        user_data.join("Local Storage").join("leveldb")
    }

    fn write(user_data: &Path, records: Records) {
        let path = leveldb(user_data);
        fs::create_dir_all(&path).unwrap();
        let mut database = DB::open(&path, Options::default()).unwrap();
        for (key, value) in records {
            database.put(&key, &value).unwrap();
        }
        database.flush().unwrap();
        database.close().unwrap();
        let port = format!(r#"{{"port":{PORT}}}"#);
        fs::write(user_data.join("server-port.json"), port).unwrap();
    }

    fn folder_with(records: Records) -> TempDir {
        let folder = tempfile::tempdir().unwrap();
        write(folder.path(), records);
        folder
    }

    /// Writes an Electron app's folder in which `entries` are stored. `handover.mjs` in `tests/app`
    /// checks the same against one that Chromium wrote.
    pub fn store(user_data: &Path, entries: &[(&str, &str)]) {
        let entries = entries.iter();
        let entries = entries.map(|(name, value)| (key(ORIGIN, name), latin_1(value)));
        write(
            user_data,
            [version(), meta()].into_iter().chain(entries).collect(),
        );
    }

    pub fn damage(user_data: &Path) {
        fs::write(leveldb(user_data).join("CURRENT"), "MANIFEST-nonsense\n").unwrap();
    }

    fn owned(entries: &[(&str, &str)]) -> Entries {
        let entries = entries.iter();
        let entries = entries.map(|(key, value)| ((*key).to_owned(), (*value).to_owned()));
        entries.collect()
    }

    #[test]
    fn every_key_of_the_react_app_is_read_and_nothing_else() {
        let folder = folder_with(vec![
            version(),
            meta(),
            (
                key(ORIGIN, "openinventory:settings"),
                latin_1(r#"{"currency":"AUD"}"#),
            ),
            (key(ORIGIN, "openinventory.itemView"), latin_1("grid")),
            (key(ORIGIN, "openinventory:selected-account"), latin_1("7")),
            (key(ORIGIN, "openinventory:organiser-rules"), latin_1("[]")),
            (
                key(ORIGIN, "openinventory:organiser-rules:7"),
                utf_16("gr\u{ef}d ☢"),
            ),
            (key(ORIGIN, "somebody else's"), latin_1("no")),
            (
                key("http://127.0.0.1:4174", "openinventory:settings"),
                latin_1("another port"),
            ),
            (
                key("http://127.0.0.1:417400", "openinventory:settings"),
                latin_1("a longer port"),
            ),
        ]);
        let expected = owned(&[
            ("openinventory.itemView", "grid"),
            ("openinventory:organiser-rules", "[]"),
            ("openinventory:organiser-rules:7", "gr\u{ef}d ☢"),
            ("openinventory:selected-account", "7"),
            ("openinventory:settings", r#"{"currency":"AUD"}"#),
        ]);
        assert_eq!(read(folder.path()).unwrap(), Some(expected));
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
        let folder = tempfile::tempdir().unwrap();
        store(folder.path(), &[("openinventory.itemView", "grid")]);
        let contents = || {
            let mut files: Vec<_> = fs::read_dir(leveldb(folder.path()))
                .unwrap()
                .map(|entry| entry.unwrap().path())
                .map(|path| (path.clone(), fs::read(path).unwrap()))
                .collect();
            files.sort();
            files
        };
        let before = contents();
        assert_eq!(read(folder.path()).unwrap().unwrap().len(), 1);
        assert_eq!(contents(), before);
    }

    #[test]
    fn a_new_user_has_nothing_and_an_unused_app_has_no_entries() {
        let new = tempfile::tempdir().unwrap();
        assert_eq!(read(new.path()).unwrap(), None);
        let unused = folder_with(vec![version()]);
        assert_eq!(read(unused.path()).unwrap(), Some(Entries::new()));
    }

    #[test]
    fn a_damaged_database_is_an_error_and_not_an_empty_one() {
        let stored = || {
            let folder = tempfile::tempdir().unwrap();
            store(folder.path(), &[("openinventory.itemView", "grid")]);
            folder
        };
        let folder = stored();
        damage(folder.path());
        assert!(read(folder.path()).is_err());

        let folder = stored();
        fs::remove_file(leveldb(folder.path()).join("CURRENT")).unwrap();
        assert!(read(folder.path()).is_err());

        let folder = stored();
        for file in fs::read_dir(leveldb(folder.path())).unwrap() {
            let path = file.unwrap().path();
            let is_data = path
                .extension()
                .is_some_and(|end| end == "ldb" || end == "log");
            if is_data {
                let size = fs::read(&path).unwrap().len();
                fs::write(&path, vec![0xff; size]).unwrap();
            }
        }
        assert!(read(folder.path()).is_err());

        // The part with the values is gone, and what says that there are some is not.
        let folder = folder_with(vec![version(), meta()]);
        assert!(matches!(read(folder.path()), Err(StorageError::Damaged)));
        // The other way round.
        let value = (key(ORIGIN, "openinventory.itemView"), latin_1("grid"));
        let folder = folder_with(vec![version(), value]);
        assert!(matches!(read(folder.path()), Err(StorageError::Damaged)));
    }

    #[test]
    fn without_a_port_nobody_knows_whose_values_they_are() {
        let folder = tempfile::tempdir().unwrap();
        store(folder.path(), &[("openinventory.itemView", "grid")]);
        for saved in ["", r#"{"port":80}"#, r#"{"port":70000}"#] {
            fs::write(folder.path().join("server-port.json"), saved).unwrap();
            let error = read(folder.path());
            assert!(matches!(error, Err(StorageError::Port(_))), "{saved}");
        }
    }
}

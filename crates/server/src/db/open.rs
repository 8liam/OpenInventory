//! Opening the database file, and setting a damaged one aside.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::{fs, io};

use jiff::Timestamp;
use rusqlite::{Connection, ffi};

use super::DbError;
use super::schema::{SCHEMA, migrate};

/// Appended to the database's own name: the file itself and what WAL mode keeps beside it.
const FILE_SUFFIXES: [&str; 3] = ["", "-wal", "-shm"];
const QUICK_CHECK_SQL: &str = "PRAGMA quick_check(1)";
const QUICK_CHECK_OK: &str = "ok";
/// Primary result codes for a file that is malformed or not a database.
const CORRUPT_CODES: [i32; 2] = [ffi::SQLITE_CORRUPT, ffi::SQLITE_NOTADB];
/// Extended result codes (e.g. SQLITE_CORRUPT_INDEX) carry the primary code in their low byte.
const PRIMARY_CODE_MASK: i32 = 0xff;
/// Opens that must fail as corrupt before the file is set aside, so a one-off misread can't move
/// a healthy database.
const CORRUPTION_CHECKS: usize = 2;
const QUARANTINE_SUFFIX: &str = ".corrupt-";
/// An ISO time without the characters Windows forbids in file names.
const QUARANTINE_STAMP: &str = "%Y-%m-%dT%H-%M-%S-%3fZ";
/// Enough for every query of [`Database`](super::Database) to stay compiled.
const STATEMENT_CACHE: usize = 32;

/// Opens the database. A corrupt file would otherwise stop the server on every start, so it is
/// set aside and a fresh one created; everything in it is re-fetchable from Steam except value
/// history, which stays in the quarantined copy. Only corruption does this: busy, locked, I/O
/// and permission errors are still errors.
pub(super) fn open_or_recover(path: &Path, now_ms: i64) -> Result<Connection, DbError> {
    for _ in 0..CORRUPTION_CHECKS {
        match open_checked(path) {
            Err(error) if is_corruption(&error) => {
                tracing::warn!(%error, "the database looks corrupt");
            }
            other => return other,
        }
    }
    let moved = quarantine(path, now_ms)?;
    tracing::error!(moved = %moved.display(), "the database is corrupt; moved it and starting fresh");
    open_checked(path)
}

fn open_checked(path: &Path) -> Result<Connection, DbError> {
    let mut connection = Connection::open(path)?;
    connection.set_prepared_statement_cache_capacity(STATEMENT_CACHE);
    connection.execute_batch(SCHEMA)?;
    migrate(&mut connection)?;
    let verdict: String = connection.query_row(QUICK_CHECK_SQL, [], |row| row.get(0))?;
    if verdict != QUICK_CHECK_OK {
        return Err(DbError::Damaged(verdict));
    }
    Ok(connection)
}

fn is_corruption(error: &DbError) -> bool {
    match error {
        DbError::Damaged(_) => true,
        DbError::Sqlite(error) => error.sqlite_error().is_some_and(|error| {
            CORRUPT_CODES.contains(&(error.extended_code.get() & PRIMARY_CODE_MASK))
        }),
        DbError::Io(_) | DbError::Json(_) => false,
    }
}

/// Moves a damaged database (and its WAL files) aside so it can be inspected, never deleted.
fn quarantine(path: &Path, now_ms: i64) -> io::Result<PathBuf> {
    let stamp = Timestamp::from_millisecond(now_ms)
        .unwrap_or_default()
        .strftime(QUARANTINE_STAMP);
    let beside = |suffix: &str| {
        let mut name = OsString::from(path);
        name.push(suffix);
        name
    };
    let set_aside = |suffix: &str| {
        let mut name = beside(suffix);
        name.push(format!("{QUARANTINE_SUFFIX}{stamp}"));
        PathBuf::from(name)
    };
    for suffix in FILE_SUFFIXES {
        let file = PathBuf::from(beside(suffix));
        if file.try_exists()? {
            fs::rename(file, set_aside(suffix))?;
        }
    }
    Ok(set_aside(""))
}

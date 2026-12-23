//! Linux: the app is one file, and the new one takes its place.

use super::{InstallError, Moment, Next};
use crate::updates::store::{Stored, check};
use std::ffi::OsStr;
use std::fs::{self, File, OpenOptions};
use std::io::Write as _;
use std::os::unix::fs::OpenOptionsExt;
use std::path::{Path, PathBuf};

/// The AppImage runtime says here which file it was started from.
#[cfg(target_os = "linux")]
const OWN_FILE: &str = "APPIMAGE";
const PROGRAM: u32 = 0o755;

/// The file this app runs from, or none when it is not an AppImage.
#[cfg(target_os = "linux")]
pub fn own_file() -> Option<PathBuf> {
    let file = std::env::var_os(OWN_FILE).map(PathBuf::from)?;
    (file.is_absolute() && file.is_file()).then_some(file)
}

/// Puts the update beside `running` first and then in its place, so there is a whole app at every
/// moment. The file that runs stays readable for the app until it ends.
pub fn install(running: &Path, update: &Stored, moment: Moment) -> Result<Next, InstallError> {
    let target = target_for(running, &update.package.name);
    let mut beside = target.clone().into_os_string();
    beside.push(".new");
    let beside = PathBuf::from(beside);
    let placed = place(update, &beside).and_then(|()| Ok(fs::rename(&beside, &target)?));
    if let Err(error) = placed {
        // It may not be there at all.
        let _ = fs::remove_file(&beside);
        return Err(error);
    }
    if target != running
        && let Err(error) = fs::remove_file(running)
    {
        tracing::warn!(%error, "the old version stays: {}", running.display());
    }
    Ok(match moment {
        Moment::Restart => Next::Start(target),
        Moment::Quit => Next::Quit,
    })
}

/// Copies and checks in one go, so what was checked is what will run.
fn place(update: &Stored, beside: &Path) -> Result<(), InstallError> {
    let source = File::open(&update.path)?;
    let mut options = OpenOptions::new();
    options
        .write(true)
        .create(true)
        .truncate(true)
        .mode(PROGRAM);
    let mut copy = options.open(beside)?;
    check(&update.package, source, |part| copy.write_all(part))?;
    copy.sync_all()?;
    Ok(())
}

/// As electron-updater does: a file named after its version gets the new name, any other name is the
/// user's own and stays.
fn target_for(running: &Path, new_name: &str) -> PathBuf {
    let name = running.file_name().and_then(OsStr::to_str);
    if name.is_some_and(names_a_version) {
        running.with_file_name(new_name)
    } else {
        running.to_owned()
    }
}

/// Whether there are three numbers with dots in between.
fn names_a_version(name: &str) -> bool {
    let is_digit = |c: char| c.is_ascii_digit();
    let parts: Vec<&str> = name.split('.').collect();
    parts.windows(3).any(|parts| match parts {
        [first, second, third] => {
            first.ends_with(is_digit)
                && !second.is_empty()
                && second.chars().all(is_digit)
                && third.starts_with(is_digit)
        }
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::updates::manifest::Package;
    use sha2::{Digest, Sha512};
    use std::os::unix::fs::PermissionsExt;
    use tempfile::TempDir;

    const NEW_NAME: &str = "OpenInventory-0.12.0-linux-x86_64.AppImage";
    const NEW: &[u8] = b"the new app";

    struct Place {
        folder: TempDir,
        update: Stored,
    }

    impl Place {
        fn new() -> Self {
            let folder = tempfile::tempdir().unwrap();
            let path = folder.path().join("downloaded");
            fs::write(&path, NEW).unwrap();
            let package = Package {
                name: NEW_NAME.to_owned(),
                sha512: Sha512::digest(NEW).into(),
                size: NEW.len() as u64,
            };
            let update = Stored { path, package };
            Self { folder, update }
        }

        fn running(&self, name: &str) -> PathBuf {
            let file = self.folder.path().join("apps").join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, b"the old app").unwrap();
            file
        }

        fn apps(&self) -> Vec<String> {
            let apps = fs::read_dir(self.folder.path().join("apps")).unwrap();
            let names = apps.map(|app| app.unwrap().file_name().into_string().unwrap());
            names.collect()
        }
    }

    #[test]
    fn a_file_with_a_version_in_its_name_gets_the_new_name() {
        let place = Place::new();
        let running = place.running("OpenInventory-0.11.0-linux-x86_64.AppImage");
        let next = install(&running, &place.update, Moment::Restart).unwrap();
        let new = running.with_file_name(NEW_NAME);
        assert_eq!(next, Next::Start(new.clone()));
        assert_eq!(place.apps(), [NEW_NAME]);
        assert_eq!(fs::read(&new).unwrap(), NEW);
        let mode = fs::metadata(&new).unwrap().permissions().mode();
        assert_eq!(mode & 0o111, 0o111, "it can be started");
        assert_eq!(mode & 0o022, 0, "others cannot change it");
    }

    #[test]
    fn a_name_the_user_chose_stays() {
        let place = Place::new();
        let running = place.running("openinventory");
        let next = install(&running, &place.update, Moment::Quit).unwrap();
        assert_eq!(next, Next::Quit);
        assert_eq!(place.apps(), ["openinventory"]);
        assert_eq!(fs::read(&running).unwrap(), NEW);
    }

    #[test]
    fn a_download_that_was_changed_replaces_nothing() {
        let place = Place::new();
        let running = place.running("openinventory");
        fs::write(&place.update.path, b"the bad app").unwrap();
        assert!(install(&running, &place.update, Moment::Quit).is_err());
        assert_eq!(place.apps(), ["openinventory"]);
        assert_eq!(fs::read(&running).unwrap(), b"the old app");
    }

    #[test]
    fn three_numbers_make_a_version() {
        for name in ["OpenInventory-0.11.0-linux.AppImage", "a1.22.3b", "x.1.2.3"] {
            assert!(names_a_version(name), "{name}");
        }
        for name in [
            "OpenInventory.AppImage",
            "app-1.2.AppImage",
            "1.x.3",
            "1..2",
            "a.1.b",
        ] {
            assert!(!names_a_version(name), "{name}");
        }
    }
}

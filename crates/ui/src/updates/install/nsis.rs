//! Windows: the installer replaces the app. It waits until the app has ended.

use super::Moment;
#[cfg(windows)]
use super::{InstallError, Next};
#[cfg(windows)]
use crate::updates::store::Stored;

/// The arguments electron-updater gives, which `packaging/windows/installer.nsi` reads. Without `/S`
/// the installer shows its progress.
fn arguments(moment: Moment) -> [&'static str; 2] {
    match moment {
        Moment::Restart => ["--updated", "--force-run"],
        Moment::Quit => ["--updated", "/S"],
    }
}

#[cfg(windows)]
pub fn install(update: &Stored, moment: Moment) -> Result<Next, InstallError> {
    use std::io::{Error, ErrorKind};
    use std::process::Command;
    update.check()?;
    let mut command = Command::new(&update.path);
    command.args(arguments(moment));
    // The app's own folder could not be replaced while a program has it as its current one.
    if let Some(folder) = update.path.parent() {
        command.current_dir(folder);
    }
    // Starting a program can bring window messages in, and GPUI is in the middle of something here.
    // They only come to the thread that has the windows, so another one starts it.
    let starting = std::thread::spawn(move || command.spawn().map(drop));
    let started = starting.join();
    started.unwrap_or_else(|_| Err(Error::from(ErrorKind::Other)))?;
    Ok(Next::Quit)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What electron-updater 6.8.11 passes from `quitAndInstall()` and on a quit.
    #[test]
    fn the_installer_is_asked_as_electron_updater_asks_it() {
        assert_eq!(arguments(Moment::Restart), ["--updated", "--force-run"]);
        assert_eq!(arguments(Moment::Quit), ["--updated", "/S"]);
    }
}

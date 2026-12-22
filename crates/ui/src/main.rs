//! `openinventory-app`: see the library.

use std::process::ExitCode;

fn main() -> ExitCode {
    match oi_ui::app::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("[openinventory] {error}");
            ExitCode::FAILURE
        }
    }
}

//! `openinventory-app`: see the library.

// Without it Windows opens a console beside the window. A debug build keeps it for the log.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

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

//! `openinventory-app`: see the library.

// Otherwise Windows opens a console beside the window.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    oi_ui::app::run();
}

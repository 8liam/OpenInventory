//! `openinventory-app`: see the library.

#[cfg(target_family = "wasm")]
fn main() {
    oi_ui::run();
}

#[cfg(not(target_family = "wasm"))]
fn main() -> std::process::ExitCode {
    match oi_ui::run() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("[openinventory] {error}");
            std::process::ExitCode::FAILURE
        }
    }
}

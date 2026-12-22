//! Quits in order when the system asks: at logout, at shutdown, or from a terminal.

use std::io;

use tauri::AppHandle;
use tauri::async_runtime::{block_on, spawn};
use tokio::signal::unix::{SignalKind, signal};

pub fn quit_when_asked(app: &AppHandle) -> io::Result<()> {
    let app = app.clone();
    // Signals are listened for from inside the runtime.
    let (mut interrupt, mut terminate) = block_on(async {
        Ok::<_, io::Error>((
            signal(SignalKind::interrupt())?,
            signal(SignalKind::terminate())?,
        ))
    })?;
    spawn(async move {
        tokio::select! {
            _ = interrupt.recv() => {}
            _ = terminate.recv() => {}
        }
        app.exit(0);
    });
    Ok(())
}

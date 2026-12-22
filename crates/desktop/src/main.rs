//! OpenInventory for the desktop: the server, run in this process, and a window that shows it.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod dialogs;
mod downloads;
mod electron;
#[cfg(target_os = "macos")]
mod menu;
mod navigation;
mod server;
#[cfg(unix)]
mod signals;
mod updates;
mod window;

use std::io::IsTerminal;
use std::process::ExitCode;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tauri::async_runtime::{JoinHandle, block_on, spawn};
use tauri::path::BaseDirectory;
use tauri::{AppHandle, Manager, RunEvent, Url};
use tokio::sync::watch;
use tokio::time::timeout;
use tracing::Level;

use config::{SERVER_HOST, SHUTDOWN_TIMEOUT, USER_DATA_FOLDER, WEB_FOLDER, message};
use electron::storage::Import;
use server::{Ended, LocalServer};
use updates::Downloaded;

/// What the running app holds on to.
struct Desktop {
    url: Url,
    /// Turned true to stop the server.
    stop: watch::Sender<bool>,
    server: Mutex<Option<JoinHandle<()>>>,
    import: Mutex<Option<Import>>,
    downloaded: Mutex<Option<Downloaded>>,
}

impl Desktop {
    fn import_script(&self) -> Option<String> {
        let import = lock(&self.import);
        import.as_ref().map(|import| import.script.clone())
    }

    fn finish_import(&self) {
        if let Some(import) = lock(&self.import).take() {
            import.finish();
        }
    }

    /// Stops the server and waits until it has let go of its connections and the database.
    fn shut_down(&self) {
        self.stop.send_replace(true);
        let Some(server) = lock(&self.server).take() else {
            return;
        };
        match block_on(async { timeout(SHUTDOWN_TIMEOUT, server).await }) {
            Ok(_) => tracing::info!("[desktop] stopped"),
            Err(_) => tracing::warn!("[server] took too long to stop"),
        }
    }
}

/// A panic elsewhere leaves nothing half-written behind these locks.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok()
}

type SetupError = Box<dyn std::error::Error>;

fn set_up(app: &AppHandle) -> Result<(), SetupError> {
    #[cfg(unix)]
    signals::quit_when_asked(app)?;

    let user_data = app.path().config_dir()?.join(USER_DATA_FOLDER);
    std::fs::create_dir_all(&user_data)?;
    let port = block_on(server::port::claim(
        &user_data,
        electron::port_patience(variable),
    ))?;
    let origin = format!("http://{SERVER_HOST}:{}", port.port);
    let url = Url::parse(&origin)?;
    let web_dir = app.path().resolve(WEB_FOLDER, BaseDirectory::Resource)?;
    let server = LocalServer::new(port, &user_data, web_dir)?;

    let (stop, stopping) = watch::channel(false);
    app.manage(Desktop {
        url: url.clone(),
        stop,
        server: Mutex::default(),
        import: Mutex::new(Import::pending(&user_data, &origin)),
        downloaded: Mutex::default(),
    });
    let running = spawn(run_server(app.clone(), server, stopping));
    *lock(&app.state::<Desktop>().server) = Some(running);

    window::allow_page_commands(app, &url)?;
    window::open(app)?;
    Ok(())
}

async fn run_server(app: AppHandle, server: LocalServer, stop: watch::Receiver<bool>) {
    match server.run(stop, || updates::start(&app)).await {
        Ok(Ended::Stopped) => {}
        Ok(Ended::GaveUp) => dialogs::fail(&app, message::SERVER_STOPPED),
        Err(error) => dialogs::fail(&app, format!("{}\n\n{error}", message::STARTUP_FAILED)),
    }
}

fn handle(app: &AppHandle, event: &RunEvent) {
    match event {
        // Nothing to stop when the app never got as far as starting the server.
        RunEvent::Exit => {
            if let Some(desktop) = app.try_state::<Desktop>() {
                desktop.shut_down();
                updates::install(app);
            }
        }
        #[cfg(target_os = "macos")]
        RunEvent::Reopen {
            has_visible_windows: false,
            ..
        } if app.webview_windows().is_empty() && app.try_state::<Desktop>().is_some() => {
            if let Err(error) = window::open(app) {
                tracing::warn!(%error, "[desktop] could not open the window");
            }
        }
        _ => {}
    }
}

fn main() -> ExitCode {
    if electron::is_install_only(variable) {
        return ExitCode::SUCCESS;
    }
    // What is logged never holds a token: they sit in types that print as hidden.
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_ansi(std::io::stdout().is_terminal())
        .init();

    let app = tauri::Builder::default()
        // First, so that a second start ends before it touches anything.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            window::focus(app);
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build());
    #[cfg(target_os = "macos")]
    let app = app
        .menu(menu::build)
        .on_menu_event(|app, event| menu::handle(app, &event));
    let app = app
        .setup(|app| {
            if let Err(error) = set_up(app.handle()) {
                let message = format!("{}\n\n{error}", message::STARTUP_FAILED);
                dialogs::fail(app.handle(), message);
            }
            Ok(())
        })
        .build(tauri::generate_context!());
    match app {
        Ok(app) => {
            app.run(|app, event| handle(app, &event));
            ExitCode::SUCCESS
        }
        Err(error) => {
            tracing::error!(%error, "[desktop] could not start");
            ExitCode::FAILURE
        }
    }
}

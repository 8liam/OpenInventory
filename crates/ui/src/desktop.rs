use crate::app::{Fonts, open_window, prepare};
use crate::assets::Assets;
use crate::platform::native::{NativeHost, RunningServer, StartError};
use oi_server::Upstreams;
use oi_server::config::ServerSettings;
use std::borrow::Cow;

#[cfg(feature = "fixture")]
mod fixture;

macro_rules! font {
    ($file:literal) => {
        Cow::Borrowed(include_bytes!(concat!("../assets/fonts/", $file)).as_slice())
    };
}

/// On a Mac the interface uses the system's own font, which is why Inter is not among them.
fn fonts() -> Fonts {
    vec![
        #[cfg(not(target_os = "macos"))]
        font!("Inter-Regular.ttf"),
        #[cfg(not(target_os = "macos"))]
        font!("Inter-Medium.ttf"),
        #[cfg(not(target_os = "macos"))]
        font!("Inter-SemiBold.ttf"),
        font!("JetBrainsMono-Regular.ttf"),
        font!("JetBrainsMono-Medium.ttf"),
        font!("Newsreader-Regular.ttf"),
    ]
}

#[derive(Debug, thiserror::Error)]
pub enum RunError {
    #[error("usage: openinventory-app")]
    Usage,
    #[error(transparent)]
    Start(#[from] StartError),
    #[cfg(feature = "fixture")]
    #[error(transparent)]
    Fixture(#[from] fixture::FixtureRunError),
}

/// The accounts in the user's data folder, or made-up ones for the tools that ask for them.
fn outside_world(settings: &ServerSettings) -> Result<Upstreams, RunError> {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    #[cfg(feature = "fixture")]
    if let Some(upstreams) = fixture::upstreams_for(&arguments, settings)? {
        return Ok(upstreams);
    }
    #[cfg(not(feature = "fixture"))]
    let _ = settings;
    if arguments.is_empty() {
        Ok(Upstreams::real().map_err(StartError::from)?)
    } else {
        Err(RunError::Usage)
    }
}

/// Starts the server, then the window, and ends both when the window closes.
pub fn run() -> Result<(), RunError> {
    tracing_subscriber::fmt().init();
    let settings = ServerSettings::from_env().map_err(StartError::from)?;
    let upstreams = outside_world(&settings)?;
    let server = RunningServer::start(settings, upstreams)?;
    let host = NativeHost::shared(
        server.address,
        server.handle(),
        server.settings_file.clone(),
    );
    gpui_platform::application().with_assets(Assets).run(|cx| {
        prepare(host, fonts(), cx);
        let mut server = Some(server);
        cx.on_app_quit(move |_| {
            if let Some(server) = server.take() {
                server.stop();
            }
            std::future::ready(())
        })
        .detach();
        cx.on_window_closed(|cx, _| cx.quit()).detach();
        open_window(cx);
    });
    Ok(())
}

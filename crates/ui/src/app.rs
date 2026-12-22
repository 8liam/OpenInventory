//! Starts the server and the window, and ends both together.

use crate::assets::Assets;
use crate::components::app_shell::Shell;
use crate::keys;
use crate::platform::{Host, NativeHost, RunningServer, StartError, set_host};
use crate::updates;
use gpui::{
    App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, px, size,
};
use oi_core::copy::brand;
use oi_server::Upstreams;
use oi_server::config::ServerSettings;
use std::borrow::Cow;
use std::rc::Rc;

#[cfg(feature = "fixture")]
mod fixture;

const WINDOW_SIZE: (f32, f32) = (1440.0, 900.0);
/// The narrowest layout there is a design for.
const SMALLEST_WINDOW: (f32, f32) = (390.0, 560.0);
const MAC_BUTTONS: (f32, f32) = (16.0, 16.0);
const APP_ID: &str = "openinventory";

pub type Fonts = Vec<Cow<'static, [u8]>>;

macro_rules! font {
    ($file:literal) => {
        Cow::Borrowed(include_bytes!(concat!("../assets/fonts/", $file)).as_slice())
    };
}

/// On a Mac the interface uses the system's own font, which is why Inter is not among them.
pub fn fonts() -> Fonts {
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

/// Sets up everything the views rely on.
pub fn prepare(host: Rc<dyn Host>, fonts: Fonts, cx: &mut App) {
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        tracing::error!(%error, "the fonts could not be loaded");
    }
    set_host(host, cx);
    gpui_base::init(cx);
    keys::bind(cx);
}

fn open_window(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(SMALLEST_WINDOW.0), px(SMALLEST_WINDOW.1))),
        titlebar: Some(TitlebarOptions {
            title: Some(brand::NAME.into()),
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(MAC_BUTTONS.0), px(MAC_BUTTONS.1))),
        }),
        app_id: Some(APP_ID.to_owned()),
        ..WindowOptions::default()
    };
    let opening = cx.open_window(options, |window, cx| cx.new(|cx| Shell::new(window, cx)));
    cx.spawn(async move |cx| match opening.await {
        Ok(_) => cx.update(|cx| cx.activate(true)),
        Err(error) => tracing::error!(%error, "the window did not open"),
    })
    .detach();
}

/// Starts the server, then the window, and ends both when the window closes.
pub fn run() -> Result<(), RunError> {
    tracing_subscriber::fmt().init();
    let settings = ServerSettings::from_env().map_err(StartError::from)?;
    let upstreams = outside_world(&settings)?;
    let server = RunningServer::start(settings, upstreams)?;
    let host = NativeHost::shared(&server);
    gpui_platform::application().with_assets(Assets).run(|cx| {
        prepare(host, fonts(), cx);
        updates::start(&server, cx);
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

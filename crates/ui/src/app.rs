//! Sets the app up, and starts and ends it.

use crate::assets::Assets;
use crate::keys;
use crate::platform::{Host, set_host};
use crate::theme::Theme;
use crate::updates;
use gpui::{AnyWindowHandle, App};
use std::borrow::Cow;
use std::io::IsTerminal;
use std::rc::Rc;
use tracing::Level;

mod config;
#[cfg(feature = "fixture")]
mod fixture;
mod launch;
mod menu;
mod outside;
mod window;
mod world;

pub use launch::{Launch, UpdatesFrom, is_quitting, quit, start};
pub use outside::{Outside, react};
pub use world::WorldError;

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

/// Sets up what every window relies on, also one that opens before there is a server.
pub fn set_up(fonts: Fonts, cx: &mut App) {
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        tracing::error!(%error, "the fonts could not be loaded");
    }
    gpui_base::init(cx);
    keys::bind(cx);
    menu::install(cx);
    Theme::of_the_system(cx).apply(cx);
}

/// Sets up everything the pages rely on.
pub fn prepare(host: Rc<dyn Host>, fonts: Fonts, cx: &mut App) {
    set_up(fonts, cx);
    set_host(host, cx);
}

/// Once per start, when the server answers and `window` shows the app.
fn on_serving(updates: Option<Rc<dyn updates::Outside>>, window: AnyWindowHandle, cx: &mut App) {
    tracing::info!("[desktop] the app is open");
    if let Some(updates) = updates {
        updates::start(updates, window, cx);
    }
}

/// Runs the app until the user quits.
pub fn run() {
    // What is logged never holds a token: they sit in types that print as hidden.
    tracing_subscriber::fmt()
        .with_max_level(Level::INFO)
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .init();
    gpui_platform::application().with_assets(Assets).run(|cx| {
        set_up(fonts(), cx);
        start(world::from_environment(), cx);
    });
}

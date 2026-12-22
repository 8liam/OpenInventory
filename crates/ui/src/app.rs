//! What both homes do once they have a platform: load the fonts, choose the host, open the window.

use crate::components::app_shell::{Shell, bind_keys};
use crate::platform::{Host, host, set_host};
use gpui::{
    App, AppContext, Bounds, TitlebarOptions, WindowBounds, WindowOptions, point, px, size,
};
use oi_core::copy::brand;
use std::borrow::Cow;
use std::rc::Rc;

const WINDOW_SIZE: (f32, f32) = (1440.0, 900.0);
/// Wide enough for the sidebar, whose corner holds a Mac window's buttons.
const SMALLEST_WINDOW: (f32, f32) = (800.0, 560.0);
const MAC_BUTTONS: (f32, f32) = (16.0, 16.0);
const APP_ID: &str = "openinventory";

pub type Fonts = Vec<Cow<'static, [u8]>>;

/// Sets up everything the views rely on.
pub fn prepare(host_of_app: Rc<dyn Host>, fonts: Fonts, cx: &mut App) {
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        tracing::error!(%error, "the fonts could not be loaded");
    }
    set_host(host_of_app, cx);
    cx.set_reduce_motion(host(cx).prefers_reduced_motion());
    bind_keys(cx);
}

pub fn open_window(cx: &mut App) {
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

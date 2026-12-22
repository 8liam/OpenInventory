//! The app's one window.

use super::config::{APP_ID, MAC_BUTTONS, SMALLEST_WINDOW, WINDOW_BACKGROUND, WINDOW_SIZE};
use crate::components::app_shell::Shell;
use gpui::{
    AnyWindowHandle, App, AppContext, AsyncApp, Bounds, Context, IntoElement, Render,
    TitlebarOptions, Window, WindowBounds, WindowOptions, div, point, prelude::*, px, rgb, size,
};
use oi_core::copy::brand;

/// The window while the server starts.
struct Starting;

impl Render for Starting {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().bg(rgb(WINDOW_BACKGROUND))
    }
}

fn options(cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(WINDOW_SIZE.0), px(WINDOW_SIZE.1)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(SMALLEST_WINDOW.0), px(SMALLEST_WINDOW.1))),
        titlebar: Some(TitlebarOptions {
            title: Some(brand::NAME.into()),
            appears_transparent: cfg!(target_os = "macos"),
            traffic_light_position: Some(point(px(MAC_BUTTONS.0), px(MAC_BUTTONS.1))),
        }),
        app_id: Some(APP_ID.to_owned()),
        ..WindowOptions::default()
    }
}

/// Opens the window, dark and empty. `None` when the system cannot open one.
pub async fn open(cx: &mut AsyncApp) -> Option<AnyWindowHandle> {
    let opening = cx.update(|cx| cx.open_window(options(cx), |_, cx| cx.new(|_| Starting)));
    match opening.await {
        Ok(window) => {
            cx.update(|cx| cx.activate(true));
            Some(window.into())
        }
        Err(error) => {
            tracing::error!(%error, "[desktop] the window did not open");
            None
        }
    }
}

/// Puts the app into the window, once there is a server to ask.
pub fn show_app(window: AnyWindowHandle, cx: &mut App) {
    let shown = window.update(cx, |_, window, cx| {
        window.replace_root(cx, Shell::new);
    });
    if shown.is_err() {
        tracing::info!("[desktop] the window was closed before the app was ready");
    }
}

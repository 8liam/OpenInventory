//! The app's one window.

use super::config::{APP_ID, FRAME, MAC_BUTTONS, SMALLEST_WINDOW, WINDOW_BACKGROUND, WINDOW_SIZE};
use crate::components::app_shell::Shell;
use gpui::{
    AnyWindowHandle, App, AppContext, AsyncApp, Bounds, Context, IntoElement, Pixels, Render, Size,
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

fn pixels((width, height): (f32, f32)) -> Size<Pixels> {
    size(px(width), px(height))
}

/// Where the window opens on a display with `area` free of taskbars: in the middle, and smaller when
/// it would not fit with its title bar and edges. When even the smallest does not fit, the title
/// bar stays in reach.
fn fitted(area: Bounds<Pixels>) -> Bounds<Pixels> {
    let start = area.origin + point(px(FRAME.side), px(FRAME.top));
    let around = size(px(FRAME.side * 2.0), px(FRAME.top + FRAME.bottom));
    let room = Bounds::new(start, area.size - around);
    let size = pixels(WINDOW_SIZE).min(&room.size);
    let size = size.max(&pixels(SMALLEST_WINDOW));
    let centred = Bounds::centered_at(room.center(), size);
    Bounds::new(centred.origin.max(&start), size)
}

fn options(cx: &App) -> WindowOptions {
    let bounds = cx.primary_display().map_or_else(
        || Bounds::new(point(px(0.0), px(0.0)), pixels(WINDOW_SIZE)),
        |display| fitted(display.visible_bounds()),
    );
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(pixels(SMALLEST_WINDOW)),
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

#[cfg(test)]
mod tests {
    use super::*;

    fn area(x: f32, y: f32, width: f32, height: f32) -> Bounds<Pixels> {
        Bounds::new(point(px(x), px(y)), pixels((width, height)))
    }

    /// The window with what the system draws around it.
    fn framed(window: Bounds<Pixels>) -> Bounds<Pixels> {
        Bounds::from_corners(
            window.origin - point(px(FRAME.side), px(FRAME.top)),
            window.bottom_right() + point(px(FRAME.side), px(FRAME.bottom)),
        )
    }

    #[test]
    fn a_big_screen_has_the_whole_window_in_the_middle() {
        let window = fitted(area(0.0, 0.0, 2560.0, 1400.0));
        assert_eq!(window.size, pixels(WINDOW_SIZE));
        let framed = framed(window);
        assert_eq!(framed.left(), px(2560.0) - framed.right());
        assert_eq!(framed.top(), px(1400.0) - framed.bottom());
    }

    #[test]
    fn a_smaller_screen_is_filled_and_not_left() {
        // Both without the 48 pixels of a taskbar, and a second display above and left of the first.
        for free in [
            area(0.0, 0.0, 1366.0, 720.0),
            area(0.0, 0.0, 1024.0, 720.0),
            area(-1366.0, -300.0, 1366.0, 720.0),
        ] {
            assert_eq!(framed(fitted(free)), free);
        }
    }

    #[test]
    fn another_display_has_the_window_on_it() {
        let window = fitted(area(2560.0, 200.0, 2560.0, 1400.0));
        let first = fitted(area(0.0, 0.0, 2560.0, 1400.0));
        assert_eq!(window.origin, first.origin + point(px(2560.0), px(200.0)));
        assert_eq!(window.size, first.size);
    }

    #[test]
    fn a_screen_too_small_for_the_smallest_window_still_shows_the_title_bar() {
        let free = area(100.0, 50.0, 320.0, 400.0);
        let window = fitted(free);
        assert_eq!(window.size, pixels(SMALLEST_WINDOW));
        assert_eq!(framed(window).origin, free.origin);
    }
}

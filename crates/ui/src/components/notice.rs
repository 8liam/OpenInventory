//! A message in a window of its own, for when there is no page to show it on. GPUI's own message
//! boxes need a window they belong to, and do not exist on Linux.

use super::button::primary_button;
use super::dialog::DialogLayer;
use super::scroll_region::scrollable;
use super::text::{paragraph, text};
use super::window_root::window_root;
use crate::keys::Dismiss;
use gpui::{
    App, AppContext, Bounds, Context, Entity, IntoElement, Render, ScrollHandle, SharedString,
    Task, TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions, div, prelude::*, px,
    size,
};
use oi_core::copy::brand;

/// Between what happened and why.
const PARAGRAPH: &str = "\n\n";

pub struct Notice {
    pub message: SharedString,
    pub button: &'static str,
    /// The button, Escape, or closing the window.
    pub on_close: fn(&mut App),
}

pub struct NoticeView {
    notice: Notice,
    scroll: ScrollHandle,
    dialogs: Entity<DialogLayer>,
}

impl NoticeView {
    fn new(notice: Notice, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let on_close = notice.on_close;
        window.on_window_should_close(cx, move |_, cx| {
            on_close(cx);
            true
        });
        // The button is there to be focused once it has been drawn. Enter presses it then.
        window.on_next_frame(|window, cx| window.focus_next(cx));
        Self {
            notice,
            scroll: ScrollHandle::new(),
            dialogs: cx.new(|cx| DialogLayer::new(window, cx)),
        }
    }
}

impl Render for NoticeView {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Notice {
            message,
            button,
            on_close,
        } = &self.notice;
        let on_close = *on_close;
        let paragraphs = message.split(PARAGRAPH);
        let paragraphs = paragraphs.map(|words| paragraph(words.to_owned(), None));
        let words = scrollable(div().id("message"), &self.scroll)
            .flex()
            .flex_1()
            .flex_col()
            .min_h(px(0.0))
            .gap(px(10.0))
            .children(paragraphs);
        let button = primary_button("close-notice", *button, false, cx)
            .child(text(*button))
            .on_click(move |_, _, cx| on_close(cx));
        let content = div()
            .flex()
            .flex_col()
            .size_full()
            .gap(px(16.0))
            .p(px(20.0))
            .on_action(move |_: &Dismiss, _, cx| on_close(cx))
            .child(words)
            .child(div().flex().flex_none().justify_end().child(button));
        window_root(content, &self.dialogs, cx)
    }
}

/// `None` when the system cannot open a window.
pub fn open_notice(
    notice: Notice,
    (width, height): (f32, f32),
    cx: &mut App,
) -> Task<Option<WindowHandle<NoticeView>>> {
    let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: Some(TitlebarOptions {
            title: Some(brand::NAME.into()),
            ..TitlebarOptions::default()
        }),
        is_minimizable: false,
        ..WindowOptions::default()
    };
    let on_close = notice.on_close;
    let opening = cx.open_window(options, |window, cx| {
        cx.new(|cx| NoticeView::new(notice, window, cx))
    });
    cx.spawn(async move |cx| match opening.await {
        Ok(window) => {
            cx.update(|cx| cx.activate(true));
            Some(window)
        }
        Err(error) => {
            tracing::error!(%error, "a message could not be shown");
            cx.update(on_close);
            None
        }
    })
}

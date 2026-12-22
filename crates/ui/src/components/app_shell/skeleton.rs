use super::config::{SIDEBAR_ICON_SIZE, SKELETON_TAB_ICON_SIZE};
use super::nav::{sidebar_entry, sidebar_list, tab_bar, tab_entry};
use super::view::{header, sidebar};
use crate::components::skeleton::Skeleton;
use crate::components::text::{text, truncated};
use crate::state::Route;
use crate::theme::colors;
use crate::viewport::Viewport;
use gpui::{App, Div, Window, div, prelude::*, px};

/// Shown until the server reports the accounts, so a returning user sees the app's frame appear
/// in place instead of a flash of the sign-in screen.
pub fn shell_skeleton(window: &mut Window, cx: &App) -> Div {
    let skeleton = Skeleton::of(window, cx);
    let block = |width, height| skeleton.block(px(width), px(height));
    let viewport = Viewport::of(window);
    let content = div()
        .flex_1()
        .min_w(px(0.0))
        .p(viewport.page_padding())
        .overflow_hidden()
        .child(block(160.0, 28.0))
        .child(block(288.0, 16.0).mt(px(2.0)).max_w_full());
    if viewport.is_medium_up() {
        let muted = colors(cx).muted_foreground;
        let entries = Route::ALL.map(|route| {
            sidebar_entry()
                .text_color(muted)
                .child(block(SIDEBAR_ICON_SIZE, SIDEBAR_ICON_SIZE))
                .child(text(route.label()))
        });
        let account = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(block(112.0, 19.0))
            .child(block(26.0, 26.0).rounded_md());
        div()
            .flex()
            .size_full()
            .child(sidebar(sidebar_list().children(entries), account, cx))
            .child(content)
    } else {
        let tabs = Route::ALL.map(|route| {
            tab_entry(window, cx)
                .flex_1()
                .min_w(px(0.0))
                .py(px(8.0))
                .child(block(SKELETON_TAB_ICON_SIZE, SKELETON_TAB_ICON_SIZE))
                .child(truncated(route.label()).max_w_full())
        });
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(header(block(96.0, 19.0), window, cx))
            .child(content)
            .child(tab_bar(cx).children(tabs))
    }
}

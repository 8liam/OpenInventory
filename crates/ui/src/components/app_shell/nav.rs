use super::config::{NAVIGATION, SIDEBAR_ICON_SIZE, TAB_ICON_SIZE, icon_of};
use crate::components::button::focus_ring;
use crate::components::icon::icon;
use crate::components::text::{text, truncated};
use crate::state::{AppState, Route};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{App, Div, Entity, FontWeight, Role, Stateful, Window, div, prelude::*, px};

fn link(route: Route, app: &Entity<AppState>, cx: &App) -> Stateful<Div> {
    let is_open = app.read(cx).route() == route;
    let app = app.clone();
    let link = div()
        .id(route.label())
        .role(Role::Link)
        .aria_label(route.label())
        .aria_selected(is_open)
        .tab_index(0)
        .cursor_pointer()
        .on_click(move |_, _, cx| app.update(cx, |app, cx| app.open(route, cx)));
    focus_ring(link, colors(cx))
}

/// The box of one entry in the sidebar.
pub fn sidebar_entry() -> Div {
    div()
        .flex()
        .h(px(32.0))
        .items_center()
        .gap(px(10.0))
        .rounded_md()
        .border_1()
        .border_color(gpui::transparent_black())
        .px(px(10.0))
}

pub fn sidebar_list() -> Div {
    div().flex().flex_1().flex_col().gap(px(2.0)).px(px(8.0))
}

/// The navigation of a wide window.
pub fn sidebar_nav(app: &Entity<AppState>, cx: &App) -> Stateful<Div> {
    let colors = colors(cx);
    let entries = Route::ALL.map(|route| {
        let group = route.label();
        let is_open = app.read(cx).route() == route;
        let tone = if is_open {
            colors.accent_foreground
        } else {
            colors.muted_foreground
        };
        let drawing = icon(icon_of(route), SIDEBAR_ICON_SIZE, tone).when(!is_open, |icon| {
            icon.group_hover(group, |style| style.text_color(colors.foreground))
        });
        let entry = sidebar_entry()
            .text_color(tone)
            .map(|entry| {
                if is_open {
                    entry
                        .border_color(colors.accent_edge)
                        .bg(colors.accent)
                        .font_weight(FontWeight::SEMIBOLD)
                } else {
                    entry.hover(|style| style.bg(colors.muted).text_color(colors.foreground))
                }
            })
            .child(drawing)
            .child(text(route.label()));
        link(route, app, cx).group(group).rounded_md().child(entry)
    });
    sidebar_list()
        .id("sidebar")
        .role(Role::Navigation)
        .aria_label(NAVIGATION)
        .children(entries)
}

/// The box of one tab, whose label shrinks a step on the narrowest phones: eight tabs leave about
/// 45px each at 360px.
pub fn tab_entry(window: &Window, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.0))
        .type_tab()
        .when(Viewport::of(window).is_tiny(), |tab| tab.text_size(px(9.0)))
        .text_color(colors(cx).muted_foreground)
}

pub fn tab_bar(cx: &App) -> Div {
    let colors = colors(cx);
    div()
        .flex()
        .flex_none()
        .border_t_1()
        .border_color(colors.border)
        .bg(colors.background)
}

/// The navigation of a narrow window, along the bottom.
pub fn tabs(app: &Entity<AppState>, window: &Window, cx: &App) -> Stateful<Div> {
    let colors = colors(cx);
    let tabs = Route::ALL.map(|route| {
        let is_open = app.read(cx).route() == route;
        let tone = if is_open {
            colors.accent_foreground
        } else {
            colors.muted_foreground
        };
        // The open page's icon sits in a small filled pill.
        let drawing = div()
            .flex()
            .h(px(24.0))
            .w(px(40.0))
            .items_center()
            .justify_center()
            .rounded_md()
            .border_1()
            .border_color(gpui::transparent_black())
            .when(is_open, |pill| {
                pill.border_color(colors.accent_edge).bg(colors.accent)
            })
            .child(icon(icon_of(route), TAB_ICON_SIZE, tone));
        let entry = tab_entry(window, cx)
            .py(px(6.0))
            .when(is_open, |tab| {
                tab.font_weight(FontWeight::SEMIBOLD)
                    .text_color(colors.foreground)
            })
            .child(drawing)
            .child(truncated(route.label()).max_w_full());
        link(route, app, cx).flex_1().min_w(px(0.0)).child(entry)
    });
    tab_bar(cx)
        .id("tabs")
        .role(Role::Navigation)
        .aria_label(NAVIGATION)
        .children(tabs)
}

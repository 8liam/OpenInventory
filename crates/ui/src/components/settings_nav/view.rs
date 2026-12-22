use super::config::{ICON_SIZE, OVERHANG, RAIL_WIDTH, icon_of, label_of};
use crate::components::button::focus_ring;
use crate::components::icon::icon;
use crate::components::scroll_region::scrollable_row;
use crate::components::text::text;
use crate::state::AppState;
use crate::theme::colors;
use crate::viewport::Viewport;
use gpui::{
    App, Div, Entity, FontWeight, Role, ScrollHandle, Stateful, Window, div, prelude::*, px,
};
use oi_core::copy::settings::NAV_LABEL;
use oi_core::settings::tabs_config::SettingsTab;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavLayout {
    /// A column beside the settings.
    Rail,
    /// A row above them, which scrolls when it does not fit.
    Row,
}

fn category(tab: SettingsTab, app: &Entity<AppState>, window: &Window, cx: &App) -> Stateful<Div> {
    let colors = colors(cx);
    let label = label_of(tab);
    let is_open = app.read(cx).settings_tab() == tab;
    let ink = if is_open {
        colors.accent_foreground
    } else {
        colors.muted_foreground
    };
    let drawing = icon(icon_of(tab), ICON_SIZE, ink).when(!is_open, |icon| {
        icon.group_hover(label, |style| style.text_color(colors.foreground))
    });
    let is_wide = Viewport::of(window).is_small_up();
    let app = app.clone();
    let entry = div()
        .id(label)
        .role(Role::Button)
        .aria_label(label)
        .aria_selected(is_open)
        .tab_index(0)
        .cursor_pointer()
        .group(label)
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.0))
        .rounded_md()
        .border_1()
        .px(px(10.0))
        .py(if is_wide { px(6.0) } else { px(10.0) })
        .text_color(ink)
        .map(|entry| {
            if is_open {
                entry
                    .border_color(colors.accent_edge)
                    .bg(colors.accent)
                    .font_weight(FontWeight::SEMIBOLD)
            } else {
                entry
                    .border_color(gpui::transparent_black())
                    .hover(|style| style.bg(colors.muted).text_color(colors.foreground))
            }
        })
        .child(drawing)
        .child(text(label))
        .on_click(move |_, _, cx| app.update(cx, |app, cx| app.open_settings(tab, cx)));
    focus_ring(entry, colors)
}

/// The categories of the settings. `scroll` is for the row.
pub fn settings_nav(
    layout: NavLayout,
    scroll: &ScrollHandle,
    app: &Entity<AppState>,
    window: &Window,
    cx: &App,
) -> Stateful<Div> {
    let categories = SettingsTab::ALL
        .iter()
        .map(|tab| category(*tab, app, window, cx));
    let nav = div()
        .id("settings-nav")
        .role(Role::Navigation)
        .aria_label(NAV_LABEL)
        .flex()
        .flex_none()
        .gap(px(4.0))
        .children(categories);
    match layout {
        NavLayout::Rail => nav.flex_col().w(RAIL_WIDTH),
        NavLayout::Row => {
            let row = nav.mx(-OVERHANG).px(OVERHANG).pb(OVERHANG);
            scrollable_row(row, scroll)
        }
    }
}

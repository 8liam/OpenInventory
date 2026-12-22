use super::config::{GAP, preview_of, scheme_columns, scheme_label};
use super::scheme_preview::scheme_preview;
use crate::components::radio_group::{RadioGroup, checked};
use crate::components::text::text;
use crate::state::AppState;
use crate::theme::{Colors, colors};
use gpui::{
    App, BoxShadow, Div, Entity, FontWeight, Pixels, Role, Stateful, Window, div, point,
    prelude::*, px,
};
use oi_core::copy::settings::appearance::COLOR_SCHEME;
use oi_core::theme::ColorScheme;

/// The card of one choice of a picker. The chosen one has a frame twice as thick.
pub fn option_card(label: &'static str, is_chosen: bool, cx: &App) -> Stateful<Div> {
    let colors = colors(cx);
    let outline = BoxShadow {
        color: colors.accent_ink,
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(1.0),
        inset: false,
    };
    div()
        .id(label)
        .role(Role::RadioButton)
        .aria_label(label)
        .aria_toggled(checked(is_chosen))
        .flex()
        .flex_col()
        .min_w(px(0.0))
        .rounded_lg()
        .border_1()
        .border_color(colors.border)
        .bg(colors.card)
        .when(is_chosen, |card| {
            card.border_color(colors.accent_ink).shadow(vec![outline])
        })
        .hover(|style| style.bg(colors.muted))
}

fn scheme_card(
    scheme: ColorScheme,
    is_chosen: bool,
    light: &Colors,
    dark: &Colors,
    cx: &App,
) -> Stateful<Div> {
    let colors = colors(cx);
    let label = scheme_label(scheme);
    let words = text(label).pb(px(2.0)).text_center();
    let words = if is_chosen {
        words.font_weight(FontWeight::SEMIBOLD)
    } else {
        words.text_color(colors.muted_foreground)
    };
    option_card(label, is_chosen, cx)
        .gap(px(8.0))
        .p(px(10.0))
        .child(scheme_preview(preview_of(scheme), light, dark))
        .child(words)
}

/// System, light and dark, each as it looks in the chosen theme.
pub fn scheme_picker(
    light: &Colors,
    dark: &Colors,
    room: Pixels,
    app: &Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let chosen = app.read(cx).settings().color_scheme;
    let place = ColorScheme::ALL.iter().position(|scheme| *scheme == chosen);
    let choose = {
        let app = app.clone();
        move |index: usize, _: &mut Window, cx: &mut App| {
            let scheme = ColorScheme::ALL[index];
            app.update(cx, |app, cx| {
                app.change_settings(|settings| settings.color_scheme = scheme, cx);
            });
        }
    };
    let count = ColorScheme::ALL.len();
    let group = RadioGroup::new("schemes", count, place, choose, window, cx);
    let cards = ColorScheme::ALL.iter().enumerate().map(|(index, scheme)| {
        let card = scheme_card(*scheme, place == Some(index), light, dark, cx);
        group.choice(card, index, cx)
    });
    div()
        .id("color-scheme")
        .role(Role::RadioGroup)
        .aria_label(COLOR_SCHEME)
        .grid()
        .grid_cols(scheme_columns(room))
        .gap(GAP)
        .children(cards.collect::<Vec<_>>())
}

use super::burst::{SIDE, burst};
use super::config::{GAP, theme_columns};
use super::flashbang::BOX;
use super::scheme_picker::option_card;
use super::swatch::Swatch;
use crate::components::radio_group::RadioGroup;
use crate::components::svg_picture::SvgPicture;
use crate::components::text::truncated;
use crate::state::AppState;
use crate::theme::{TypeScale, colors};
use gpui::{
    App, Div, Entity, FontWeight, Pixels, Role, Stateful, Window, div, prelude::*, px, relative,
};
use oi_core::copy::settings::appearance::PALETTE;
use oi_core::theme::PaletteId;

const STAGE_HEIGHT: Pixels = px(124.0);
const STAGE_TOP: Pixels = px(12.0);
const GRENADE_HEIGHT: Pixels = px(100.0);
/// How far a grenade rises under the pointer, and once its theme is chosen.
const HOVER_RISE: Pixels = px(-4.0);
const CHOSEN_RISE: Pixels = px(-8.0);

/// A theme's grenade; the chosen one goes off.
fn theme_card(swatch: &Swatch, is_chosen: bool, cx: &App) -> Stateful<Div> {
    let colors = colors(cx);
    let name = swatch.name;
    let width = GRENADE_HEIGHT * (BOX.0 / BOX.1);
    let art = if is_chosen {
        &swatch.chosen
    } else {
        &swatch.idle
    };
    let grenade = div()
        .relative()
        .flex_none()
        .w(width)
        .h(GRENADE_HEIGHT)
        .map(|grenade| {
            if is_chosen {
                grenade.top(CHOSEN_RISE)
            } else {
                grenade.group_hover(name, |style| style.top(HOVER_RISE))
            }
        })
        .child(SvgPicture::new(
            "grenade",
            art.clone(),
            width,
            GRENADE_HEIGHT,
        ));
    let flash = is_chosen.then(|| {
        burst("burst", &swatch.core, &swatch.colors, cx)
            .absolute()
            .left(relative(0.5))
            .top(relative(0.5))
            .ml(SIDE / -2.0)
            .mt(SIDE / -2.0)
    });
    let stage = div()
        .relative()
        .flex()
        .flex_none()
        .w_full()
        .h(STAGE_HEIGHT)
        .items_center()
        .justify_center()
        .pt(STAGE_TOP)
        .children(flash)
        .child(grenade);
    let label = truncated(name)
        .w_full()
        .px(px(8.0))
        .pb(px(12.0))
        .type_xs()
        .text_center();
    let label = if is_chosen {
        label
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(colors.foreground)
    } else {
        label
            .font_weight(FontWeight::MEDIUM)
            .text_color(colors.muted_foreground)
    };
    option_card(name, is_chosen, cx)
        .group(name)
        .items_center()
        .overflow_hidden()
        .child(stage)
        .child(label)
}

/// The themes, each with a flashbang in its colours.
pub fn theme_picker(
    swatches: &[Swatch],
    chosen: PaletteId,
    room: Pixels,
    app: &Entity<AppState>,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let place = swatches.iter().position(|swatch| swatch.palette == chosen);
    let choose = {
        let app = app.clone();
        let themes: Vec<PaletteId> = swatches.iter().map(|swatch| swatch.palette).collect();
        move |index: usize, _: &mut Window, cx: &mut App| {
            let palette = themes[index];
            app.update(cx, |app, cx| {
                app.change_settings(|settings| settings.palette = palette, cx);
            });
        }
    };
    let group = RadioGroup::new("themes", swatches.len(), place, choose, window, cx);
    let cards = swatches.iter().enumerate().map(|(index, swatch)| {
        let card = theme_card(swatch, place == Some(index), cx);
        group.choice(card, index, cx)
    });
    div()
        .id("theme")
        .role(Role::RadioGroup)
        .aria_label(PALETTE)
        .grid()
        .grid_cols(theme_columns(room))
        .gap(GAP)
        .children(cards.collect::<Vec<_>>())
}

use super::scheme_picker::scheme_picker;
use super::swatch::{Swatch, swatches};
use super::theme_picker::theme_picker;
use crate::components::settings_section::{SectionExtras, settings_section};
use crate::state::AppState;
use crate::theme::{Colors, Theme};
use gpui::{
    Context, Entity, IntoElement, Pixels, Render, Subscription, Window, div, prelude::*, px,
};
use oi_core::copy::settings::appearance as copy;
use oi_core::theme::{PaletteId, ResolvedScheme};

/// Settings > Appearance: light or dark, and the theme.
pub struct SettingsAppearance {
    app: Entity<AppState>,
    /// How wide the page is, which decides on the columns of the pickers.
    room: Pixels,
    /// The theme the previews are painted in.
    palette: PaletteId,
    light: Colors,
    dark: Colors,
    /// The scheme the swatches are painted in.
    scheme: ResolvedScheme,
    swatches: Vec<Swatch>,
    _watch: Subscription,
}

impl SettingsAppearance {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let palette = app.read(cx).settings().palette;
        let scheme = cx.global::<Theme>().scheme;
        let colors = |scheme| Theme::new(palette, scheme).colors;
        Self {
            // The app says nothing when the system turns dark, and the theme does.
            _watch: cx.observe_global::<Theme>(|this, cx| this.sync(cx)),
            app,
            room: px(0.0),
            palette,
            light: colors(ResolvedScheme::Light),
            dark: colors(ResolvedScheme::Dark),
            scheme,
            swatches: swatches(scheme),
        }
    }

    pub fn set_room(&mut self, room: Pixels) {
        self.room = room;
    }

    fn sync(&mut self, cx: &mut Context<Self>) {
        let palette = self.app.read(cx).settings().palette;
        if palette != self.palette {
            self.palette = palette;
            self.light = Theme::new(palette, ResolvedScheme::Light).colors;
            self.dark = Theme::new(palette, ResolvedScheme::Dark).colors;
        }
        let scheme = cx.global::<Theme>().scheme;
        if scheme != self.scheme {
            self.scheme = scheme;
            self.swatches = swatches(scheme);
        }
        cx.notify();
    }
}

impl Render for SettingsAppearance {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (app, room) = (&self.app, self.room);
        let schemes = scheme_picker(&self.light, &self.dark, room, app, window, cx);
        let themes = theme_picker(&self.swatches, self.palette, room, app, window, cx);
        let extras = SectionExtras::default;
        div()
            .flex()
            .flex_col()
            .gap(px(32.0))
            .child(settings_section(copy::COLOR_SCHEME, extras(), schemes, cx))
            .child(settings_section(copy::PALETTE, extras(), themes, cx))
    }
}

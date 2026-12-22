//! What stands beside the title: export, search, the pickers and the toggles.

use super::page::ItemsPage;
use crate::assets::icons;
use crate::components::button::{button, pressed_button};
use crate::components::export_items::export_items;
use crate::components::icon::icon;
use crate::components::select::Select;
use crate::components::text::text;
use crate::components::tiers_help::TiersHelp;
use crate::components::view_toggle::view_toggle;
use crate::state::Scope;
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{AnyElement, Context, Div, Pixels, Stateful, Toggled, Window, div, prelude::*, px};
use oi_core::copy::item_columns::{LOCATION, TYPE};
use oi_core::copy::items::{ACCOUNT_FILTER_LABEL, HIGHLIGHTS_ONLY};

const SEARCH_WIDTH: Pixels = px(224.0);
const PICKER_WIDTH: Pixels = px(192.0);
/// With the owners in it too, the list of locations opens wider.
const OWNED_LOCATIONS_WIDTH: Pixels = px(264.0);
const GEM_SIZE: f32 = 14.0;
/// High enough for a finger.
const NARROW_HEIGHT: Pixels = px(36.0);
const PRESSED_BORDER_SHARE: f32 = 0.6;
const PRESSED_SHARE: f32 = 0.15;
const NARROW_COLUMNS: u16 = 2;

/// How a control shares the two columns of a narrow window. A wide one has them all in a row.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Span {
    Half,
    Whole,
}

impl ItemsPage {
    pub(super) fn controls(&self, window: &Window, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let is_wide = Viewport::of(window).is_small_up();
        let place = |control: AnyElement, width: Option<Pixels>, span: Span| {
            let place = div().min_w(px(0.0)).child(control);
            if is_wide {
                return place.flex_none().when_some(width, Styled::w);
            }
            place.when(span == Span::Whole, |place| place.col_span(NARROW_COLUMNS))
        };
        let exports = self.inventory.as_ref().map(|inventory| {
            let currency = inventory.currency.clone().into();
            export_items(&self.collection, &currency, window, cx)
        });
        let exports = exports.into_iter().flatten();
        let exports = exports.map(|button| {
            let button = button.when(!is_wide, Styled::w_full);
            place(button.into_any_element(), None, Span::Half)
        });
        let search = place(
            self.search.clone().into_any_element(),
            Some(SEARCH_WIDTH),
            Span::Whole,
        );
        let is_all = self.app.read(cx).scope() == Some(Scope::All);
        let account = is_all.then(|| {
            let picker = self.account_picker(cx);
            place(picker.into_any_element(), Some(PICKER_WIDTH), Span::Whole)
        });
        let pickers = [
            self.location_picker(is_all, cx).into_any_element(),
            self.type_picker(cx).into_any_element(),
        ];
        let pickers = pickers.map(|picker| place(picker, Some(PICKER_WIDTH), Span::Half));
        let toggles = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(self.highlights_toggle(is_wide, cx))
            .child(TiersHelp)
            .child(view_toggle(&self.app, cx));
        let toggles = place(toggles.into_any_element(), None, Span::Whole);
        let controls = exports
            .chain([search])
            .chain(account)
            .chain(pickers)
            .chain([toggles]);
        if is_wide {
            return controls.map(IntoElement::into_any_element).collect();
        }
        let grid = div()
            .grid()
            .w_full()
            .grid_cols(NARROW_COLUMNS)
            .gap(px(8.0))
            .children(controls);
        vec![grid.into_any_element()]
    }

    fn account_picker(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let choose = cx.listener(|this, account, _, cx| {
            this.filters.pick_account(Clone::clone(account));
            this.refilter(cx);
        });
        let options = self.filters.account_options.clone();
        let now = self.filters.account();
        Select::new("account", ACCOUNT_FILTER_LABEL, options, now, choose)
    }

    fn location_picker(&self, is_all: bool, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let choose = cx.listener(|this, location, _, cx| {
            this.filters.pick_location(Clone::clone(location));
            this.refilter(cx);
        });
        let options = self.filters.location_options.clone();
        let select = Select::new(
            "location",
            LOCATION,
            options,
            self.filters.location(),
            choose,
        );
        if is_all {
            select.list_min_width(OWNED_LOCATIONS_WIDTH)
        } else {
            select
        }
    }

    fn type_picker(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let choose = cx.listener(|this, kind, _, cx| {
            this.filters.pick_type(Clone::clone(kind));
            this.refilter(cx);
        });
        let options = self.filters.type_options.clone();
        Select::new("type", TYPE, options, self.filters.kind(), choose)
    }

    fn highlights_toggle(&self, is_wide: bool, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = colors(cx);
        let is_on = self.filters.highlights_only;
        let ink = if is_on {
            colors.accent_ink
        } else {
            colors.muted_foreground
        };
        let (id, tint) = ("highlights-only", colors.accent.opacity(PRESSED_SHARE));
        let toggle = if is_on {
            pressed_button(id, HIGHLIGHTS_ONLY, tint, cx)
                .aria_toggled(Toggled::True)
                .border_color(colors.accent_ink.opacity(PRESSED_BORDER_SHARE))
        } else {
            button(id, HIGHLIGHTS_ONLY, false, cx).aria_toggled(Toggled::False)
        };
        toggle
            .px(px(10.0))
            .type_xs()
            .when(!is_wide, |button| button.h(NARROW_HEIGHT))
            .child(icon(icons::GEM, GEM_SIZE, ink))
            .child(text(HIGHLIGHTS_ONLY))
            .on_click(cx.listener(|this, _, _, cx| {
                this.filters.highlights_only = !this.filters.highlights_only;
                this.refilter(cx);
            }))
    }
}

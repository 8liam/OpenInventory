//! The units, and beside them what the selected one holds.

use super::page::StoragePage;
use crate::components::item_table_skeleton::item_table_skeleton;
use crate::components::skeleton::{Skeleton, loading_region};
use crate::components::text::{paragraph, text, truncated};
use crate::components::unit_card::{ITEMS, UnitCard, UnitContents};
use crate::components::unit_strip::{CARD_WIDTH, COLUMN_WIDTH, UnitStrip};
use crate::components::view_toggle::view_toggle;
use crate::state::AppState;
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{AnyElement, Context, Div, FontWeight, Pixels, Window, div, prelude::*, px};
use oi_core::copy::storage::{SELECT_UNIT, UNIT_EMPTY, VALUE};
use oi_core::storage::types::{AccountState, StorageUnit};
use oi_core::utils::format::format_money;
use oi_core::utils::plural::format_count;

/// From this much room the units stand beside the contents: 56rem, enough for a table with every
/// column it needs.
const SPLIT_WIDTH: Pixels = px(896.0);
/// Between the line about the unit, the bar of a selection and the items.
pub(super) const CONTENTS_GAP: Pixels = px(12.0);
const SEPARATOR: &str = " · ";

impl StoragePage {
    /// Whether what is known of a unit is about to change.
    fn is_pending(&self, unit: &StorageUnit, app: &AppState) -> bool {
        let has_items = self.contents.contains_key(&unit.id);
        // A loaded unit that reports items we do not have waits for the next answer, but only
        // while the one on screen is older than the latest news. A newer one that still has none
        // is the answer: the Game Coordinator can time out and hand over nothing. A load that
        // failed ends the wait too, and its banner offers to try again.
        let is_outdated = self.arrived_at != app.revision() && app.stale_loads().is_empty();
        self.inventory.is_none()
            || (!unit.loaded && app.is_loading_units())
            || (is_outdated && unit.loaded && unit.item_count > 0 && !has_items)
    }

    pub(super) fn split(
        &self,
        account: &AccountState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let content_width = Viewport::of(window).content_width();
        let is_column = content_width >= SPLIT_WIDTH;
        let units = &account.snapshot.units;
        let nothing = UnitContents::default();
        let currency = self.app.read(cx).currency();
        let selected = self.selected_unit(units).map(|unit| unit.id.as_str());
        let mut cards = Vec::with_capacity(units.len());
        let mut focus = Vec::with_capacity(units.len());
        for unit in units {
            let Some(state) = self.units.get(&unit.id) else {
                continue;
            };
            let id = unit.id.clone();
            let select = cx.listener(move |this, _, _, cx| this.select(&id, cx));
            let card = UnitCard {
                unit,
                contents: self.contents.get(&unit.id).unwrap_or(&nothing),
                currency,
                width: if is_column { COLUMN_WIDTH } else { CARD_WIDTH },
                is_selected: selected == Some(unit.id.as_str()),
                is_loading: self.is_pending(unit, self.app.read(cx)),
                editor: &state.editor,
                focus: &state.focus,
            };
            cards.push(card.element(select, window, cx));
            focus.push(state.focus.clone());
        }
        let strip = UnitStrip {
            cards,
            focus: focus.into(),
            scroll: self.scroll.clone(),
            row_width: (!is_column).then_some(content_width),
        };
        div()
            .flex()
            .flex_1()
            .min_h(px(0.0))
            .gap(px(16.0))
            .when(!is_column, Styled::flex_col)
            .child(strip.element(cx))
            .child(self.contents(units, window, cx))
    }

    fn contents(&self, units: &[StorageUnit], window: &mut Window, cx: &mut Context<Self>) -> Div {
        let selected = self.selected_unit(units);
        let is_pending = selected.is_some_and(|unit| self.is_pending(unit, self.app.read(cx)));
        let line = selected.map(|unit| self.line(unit, is_pending, window, cx));
        div()
            .flex()
            .flex_1()
            .min_w(px(0.0))
            .min_h(px(0.0))
            .flex_col()
            .gap(CONTENTS_GAP)
            .children(line)
            .child(self.bar.clone())
            .child(self.list(selected, is_pending, window, cx))
    }

    /// The unit's name, how much is in it and what that is worth.
    fn line(
        &self,
        unit: &StorageUnit,
        is_pending: bool,
        window: &mut Window,
        cx: &Context<Self>,
    ) -> Div {
        let colors = colors(cx);
        let value = if is_pending {
            Skeleton::of(window, cx).block(px(56.0), px(16.0))
        } else {
            let value = self.contents.get(&unit.id);
            let value = value.map_or(0.0, |contents| contents.value);
            text(format_money(value, self.app.read(cx).currency()))
                .flex_none()
                .tabular()
                .text_color(colors.foreground)
        };
        let count = format_count(unit.item_count as usize, ITEMS);
        let words = div()
            .flex()
            .flex_wrap()
            .min_w(px(0.0))
            .items_center()
            .text_color(colors.muted_foreground)
            .child(
                truncated(unit.name.clone())
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(colors.foreground),
            )
            .child(text(format!("{SEPARATOR}{count}{SEPARATOR}{VALUE} ")))
            .child(value);
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(words)
            .child(view_toggle(&self.app, cx))
    }

    fn list(
        &self,
        selected: Option<&StorageUnit>,
        is_pending: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        if !self.collection.read(cx).visible().is_empty() {
            return self.collection.clone().into_any_element();
        }
        if is_pending {
            let rows = item_table_skeleton(false, false, window, cx);
            return loading_region(rows).into_any_element();
        }
        let words = if selected.is_some_and(|unit| unit.loaded) {
            UNIT_EMPTY
        } else {
            SELECT_UNIT
        };
        paragraph(words, None)
            .text_color(colors(cx).muted_foreground)
            .into_any_element()
    }
}

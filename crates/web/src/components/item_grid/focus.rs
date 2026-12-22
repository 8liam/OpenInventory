//! Moving through the cards with the keyboard.

use super::config::{FOCUS_INSET, GAP, KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_UP};
use super::rows::GridContext;
use crate::components::data_table::{
    KEY_ACTIVATE, KEY_FIRST, KEY_LAST, KEY_PAGE_DOWN, KEY_PAGE_UP,
};
use crate::components::item_grid_card::CARD_INDEX_ATTRIBUTE;
use crate::dom::{after_render, focus_without_scroll};
use leptos::ev::KeyboardEvent;
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;

impl GridContext {
    fn last_index(self) -> usize {
        self.ordered.read().len().saturating_sub(1)
    }

    /// Roving focus over a windowed list: one card is tabbable; if it is scrolled out of the DOM
    /// the first mounted card takes over, so Tab still lands in the grid.
    pub fn tabbable_index(self) -> usize {
        let active = self.active.get().min(self.last_index());
        let columns = self.columns.get();
        let window = self.virtualizer.window();
        if window.contains(&(active / columns)) {
            active
        } else {
            window.start * columns
        }
    }

    fn move_focus(self, index: usize) {
        let next = index.min(untrack(|| self.last_index()));
        self.active.set(next);
        self.virtualizer
            .scroll_to(next / self.columns.get_untracked());
        after_render(move || {
            let Some(scroller) = self.scroller.try_get_untracked().flatten() else {
                return;
            };
            let selector = format!("[{CARD_INDEX_ATTRIBUTE}=\"{next}\"]");
            let card = scroller.query_selector(&selector).ok().flatten();
            if let Some(card) = card.and_then(|card| card.dyn_into::<HtmlElement>().ok()) {
                focus_without_scroll(&card);
                show_outline(&scroller, &card);
            }
        });
    }

    fn cards_per_page(self) -> usize {
        let scroller = self.scroller.get_untracked();
        let height = scroller.map_or(0, |scroller| scroller.client_height());
        let rows = f64::from(height) / (self.card_height + GAP);
        // Never negative, and a screen holds a few rows.
        (rows as usize).max(1) * self.columns.get_untracked()
    }

    pub fn on_key_down(self, event: &KeyboardEvent, index: usize, key: &str) {
        // Keys from the checkbox inside the card keep their own behaviour.
        if event.target() != event.current_target() {
            return;
        }
        let columns = self.columns.get_untracked();
        let back = |by: usize| self.move_focus(index.saturating_sub(by));
        match event.key().as_str() {
            KEY_RIGHT => self.move_focus(index + 1),
            KEY_LEFT => back(1),
            KEY_DOWN => self.move_focus(index + columns),
            KEY_UP => back(columns),
            KEY_PAGE_DOWN => self.move_focus(index + self.cards_per_page()),
            KEY_PAGE_UP => back(self.cards_per_page()),
            KEY_FIRST => self.move_focus(0),
            KEY_LAST => self.move_focus(untrack(|| self.last_index())),
            pressed if KEY_ACTIVATE.contains(&pressed) => match self.selection {
                Some(selection) => selection.toggle(key.to_owned()),
                None => return,
            },
            _ => return,
        }
        event.prevent_default();
    }
}

/// Keeps the outline and its offset inside the scroll area.
fn show_outline(scroller: &web_sys::HtmlDivElement, card: &HtmlElement) {
    let card = card.get_bounding_client_rect();
    let visible = scroller.get_bounding_client_rect();
    let above = card.top() - visible.top() - FOCUS_INSET;
    let below = card.bottom() - visible.bottom() + FOCUS_INSET;
    let by = if above < 0.0 {
        above
    } else if below > 0.0 {
        below
    } else {
        return;
    };
    scroller.scroll_by_with_x_and_y(0.0, by);
}

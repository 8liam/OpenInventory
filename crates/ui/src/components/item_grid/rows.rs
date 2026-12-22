use gpui::{Canvas, Context, ListAlignment, ListOffset, ListState, Pixels, canvas, prelude::*, px};
use std::cell::Cell;
use std::rc::Rc;

use super::config::OVERDRAW;

/// The rows of the grid as GPUI's list knows them. It learns the height of a row when it draws it,
/// so the others need an estimate for the scrollbar to know how far there is to go.
pub struct Rows {
    pub list: ListState,
    /// The width of the list for which every row has a height.
    estimated_at: Rc<Cell<Pixels>>,
}

impl Default for Rows {
    fn default() -> Self {
        Self {
            list: ListState::new(0, ListAlignment::Top, OVERDRAW),
            estimated_at: Rc::default(),
        }
    }
}

impl Rows {
    /// Other rows, from `top` on. Past the last row that is the end.
    pub fn reset(&self, count: usize, top: ListOffset, estimate: Pixels) {
        self.list.reset_with_uniform_height(count, estimate);
        self.list.scroll_to(top);
    }

    /// Brings `row` into view. How far a row is that was never drawn is not known, so that one goes
    /// to the top; the list then fills the rest, also when it is the last.
    pub fn reveal(&self, row: usize) {
        if self.list.bounds_for_item(row).is_some() {
            self.list.scroll_to_reveal_item(row);
        } else {
            self.list.scroll_to(ListOffset {
                item_ix: row,
                offset_in_item: px(0.0),
            });
        }
    }

    /// Gives rows without a height the estimate. To be called before the list is drawn.
    pub fn estimate(&self, height: Pixels) {
        let width = self.list.viewport_bounds().size.width;
        if self.estimated_at.replace(width) != width {
            // A copy is the same list.
            self.list.clone().with_uniform_item_height(height);
        }
    }

    /// The list forgets every height when it is drawn at another width, the first time too. This
    /// goes after it and asks for one more frame, which starts with [`Self::estimate`].
    pub fn watch_width<V: 'static>(&self, cx: &Context<V>) -> Canvas<()> {
        let (list, estimated_at, view) = (
            self.list.clone(),
            Rc::clone(&self.estimated_at),
            cx.entity_id(),
        );
        let check = move |_, _: &mut _, cx: &mut gpui::App| {
            if list.viewport_bounds().size.width != estimated_at.get() {
                cx.defer(move |cx| cx.notify(view));
            }
        };
        canvas(check, |_, (), _, _| {}).absolute().size_0()
    }
}

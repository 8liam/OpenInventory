//! The two steps of a move: where to, and whether to go.

use super::config::{
    BACK, CHOOSE_WIDTH, CONFIRM_BUTTON, DESTINATION, MOVE, VIA_INVENTORY, confirm,
};
use super::destination::{is_open, location_name};
use super::view::TransferBar;
use crate::components::button::{button, primary_button};
use crate::components::select::Select;
use crate::components::text::{paragraph, text};
use crate::theme::{TypeScale, colors};
use gpui::{App, Context, Div, SharedString, div, prelude::*, px};

impl TransferBar {
    /// The destination and the button that asks for the move.
    pub(super) fn picker(&self, is_blocked: bool, is_wide: bool, cx: &mut Context<Self>) -> Div {
        let count = self.now.selected.len();
        let options = self.origin.destinations(&self.now.units, count);
        let cannot_move = is_blocked || !is_open(&self.destination, &options);
        let choose = cx.listener(|this, id: &String, _, cx| {
            this.destination.clone_from(id);
            cx.notify();
        });
        let destination = self.destination.clone();
        let select = Select::new("destination", DESTINATION, options, destination, choose);
        let place = div().when(is_wide, |place| place.w(CHOOSE_WIDTH));
        let label = is_wide.then(|| text(DESTINATION));
        let ask = primary_button("move", MOVE, cannot_move, cx)
            .track_focus(&self.move_button.clone().tab_stop(!cannot_move))
            .child(text(MOVE))
            .when(!cannot_move, |button| {
                button.on_click(cx.listener(|this, _, window, cx| this.ask(window, cx)))
            });
        div()
            .flex()
            .gap(px(8.0))
            .map(|picker| {
                if is_wide {
                    picker.flex_1().items_center().justify_end()
                } else {
                    picker.w_full().flex_col()
                }
            })
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .text_color(colors(cx).muted_foreground)
                    .children(label)
                    .child(
                        place
                            .min_w(px(0.0))
                            .when(!is_wide, |place| place.flex_1())
                            .child(select.disabled(is_blocked)),
                    ),
            )
            .child(ask)
    }

    pub(super) fn question(&self, is_blocked: bool, cx: &mut Context<Self>) -> Option<Div> {
        let from = self.origin.from.as_deref()?;
        let units = &self.now.units;
        let words = confirm(
            self.now.selected.len(),
            &location_name(from, units),
            &location_name(&self.destination, units),
        );
        let cannot_move = is_blocked || self.submitting;
        let passes_inventory = self.origin.passes_inventory(&self.destination);
        let submit = primary_button("confirm", CONFIRM_BUTTON, cannot_move, cx)
            .track_focus(&self.confirm_button.clone().tab_stop(!cannot_move))
            .child(text(CONFIRM_BUTTON))
            .on_click(cx.listener(|this, _, _, cx| this.submit(cx)));
        let is_waiting = self.submitting;
        let back = button("back", BACK, is_waiting, cx)
            .child(text(BACK))
            .when(!is_waiting, |button| {
                button.on_click(cx.listener(|this, _, window, cx| this.back(window, cx)))
            });
        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(paragraph(words, None))
                .children(passes_inventory.then(|| note(VIA_INVENTORY, cx)))
                .child(div().flex().gap(px(8.0)).child(submit).child(back)),
        )
    }
}

/// A quiet line under what it explains.
pub(super) fn note(words: impl Into<SharedString>, cx: &App) -> Div {
    paragraph(words, None)
        .type_xs()
        .text_color(colors(cx).muted_foreground)
}

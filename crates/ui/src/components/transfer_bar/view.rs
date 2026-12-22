use super::config::{
    BACK, CLEAR, CONFIRM_BUTTON, DESTINATION, MOVE, NO_DESTINATION, REGION_LABEL, VIA_INVENTORY,
    confirm, selected_label,
};
use super::destination::{Origin, is_open, location_name};
use crate::components::button::{button, pressable, primary_button};
use crate::components::panel::card;
use crate::components::reveal::Reveal;
use crate::components::select::Select;
use crate::components::text::{paragraph, text};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    App, Context, Div, EventEmitter, FocusHandle, FontWeight, Pixels, Render, Role, SharedString,
    Window, div, prelude::*, px,
};
use oi_core::items::listed_item::ListedItem;
use oi_core::storage::types::{StorageUnit, TransferRequest};
use std::sync::Arc;

const SELECT_WIDTH: Pixels = px(240.0);

/// What the bar is about: the page's selection, and where its items could go.
#[derive(Clone, Default)]
pub struct Move {
    /// They may be in several places, and then nothing can move.
    pub selected: Vec<Arc<ListedItem>>,
    /// The units of the account the selected items belong to.
    pub units: Vec<StorageUnit>,
    /// Shown beside the count while there are several accounts, so it is clear which one a move
    /// acts on.
    pub account_name: Option<SharedString>,
    /// Whether that account has a transfer running.
    pub busy: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TransferBarEvent {
    /// Nothing should be selected any more.
    Clear,
    /// The user confirmed a move. Once the server has answered, call [`TransferBar::answer`].
    Move(TransferRequest),
}

/// The bar that rises while items are selected. A move has to be confirmed.
pub struct TransferBar {
    now: Move,
    origin: Origin,
    destination: String,
    confirming: bool,
    submitting: bool,
    error: Option<SharedString>,
    reveal: Reveal,
    move_button: FocusHandle,
    confirm_button: FocusHandle,
}

impl EventEmitter<TransferBarEvent> for TransferBar {}

impl TransferBar {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            now: Move::default(),
            origin: Origin::default(),
            destination: NO_DESTINATION.to_owned(),
            confirming: false,
            submitting: false,
            error: None,
            reveal: Reveal::default(),
            move_button: cx.focus_handle().tab_index(0).tab_stop(true),
            confirm_button: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }

    pub fn set(&mut self, now: Move, cx: &mut Context<Self>) {
        let has_items = !now.selected.is_empty();
        self.reveal.set_open(has_items, |this| &mut this.reveal, cx);
        if !has_items {
            // The bar goes down with what it said last, and starts over when it rises again.
            self.start_over();
            return;
        }
        let origin = Origin::of(&now.selected);
        self.now = now;
        // A move is chosen for one account and place, so another selection starts it over.
        if origin != self.origin {
            self.origin = origin;
            self.start_over();
        }
        // So does a destination that filled up or went away.
        if !self.submitting && !self.can_go() {
            self.confirming = false;
        }
        cx.notify();
    }

    /// How the move that was asked for with [`TransferBarEvent::Move`] was received.
    pub fn answer(&mut self, outcome: Result<(), SharedString>, cx: &mut Context<Self>) {
        self.submitting = false;
        match outcome {
            Ok(()) => {
                self.start_over();
                cx.emit(TransferBarEvent::Clear);
            }
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }

    fn start_over(&mut self) {
        NO_DESTINATION.clone_into(&mut self.destination);
        self.confirming = false;
        self.error = None;
    }

    fn can_go(&self) -> bool {
        let count = self.now.selected.len();
        is_open(
            &self.destination,
            &self.origin.destinations(&self.now.units, count),
        )
    }

    fn ask(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.confirming = true;
        // The two buttons swap places, and the focus goes with them.
        window.focus(&self.confirm_button, cx);
        cx.notify();
    }

    fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.confirming = false;
        window.focus(&self.move_button, cx);
        cx.notify();
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        let Origin {
            account_id: Some(account_id),
            from: Some(from),
        } = self.origin.clone()
        else {
            return;
        };
        if self.submitting || !self.reveal.is_open() || !self.can_go() {
            return;
        }
        self.submitting = true;
        self.error = None;
        let items = self.now.selected.iter();
        cx.emit(TransferBarEvent::Move(TransferRequest {
            account_id,
            from,
            to: self.destination.clone(),
            item_ids: items.map(|item| item.id.clone()).collect(),
        }));
        cx.notify();
    }

    /// The destination and the button that asks for the move.
    fn picker(&self, is_blocked: bool, is_wide: bool, cx: &mut Context<Self>) -> Div {
        let count = self.now.selected.len();
        let options = self.origin.destinations(&self.now.units, count);
        let cannot_move = is_blocked || !is_open(&self.destination, &options);
        let choose = cx.listener(|this, id: &String, _, cx| {
            this.destination.clone_from(id);
            cx.notify();
        });
        let destination = self.destination.clone();
        let select = Select::new("destination", DESTINATION, options, destination, choose);
        let place = div().when(is_wide, |place| place.w(SELECT_WIDTH));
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

    fn question(&self, cx: &mut Context<Self>) -> Option<Div> {
        let from = self.origin.from.as_deref()?;
        let units = &self.now.units;
        let words = confirm(
            self.now.selected.len(),
            &location_name(from, units),
            &location_name(&self.destination, units),
        );
        let passes_inventory = self.origin.passes_inventory(&self.destination);
        let submit = primary_button("confirm", CONFIRM_BUTTON, self.submitting, cx)
            .track_focus(&self.confirm_button.clone().tab_stop(!self.submitting))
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

    fn bar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let is_wide = Viewport::of(window).is_small_up();
        let count = self.now.selected.len();
        let blocker = self.origin.blocker(count, self.now.busy);
        let colors = colors(cx);
        let account = self.now.account_name.clone().map(|name| note(name, cx));
        let clear = pressable("clear", CLEAR, cx)
            .rounded_sm()
            .text_color(colors.muted_foreground)
            .hover(|style| style.text_color(colors.foreground))
            .child(text(CLEAR))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(TransferBarEvent::Clear)));
        let picker = (!self.confirming).then(|| self.picker(blocker.is_some(), is_wide, cx));
        let question = self.confirming.then(|| self.question(cx)).flatten();
        let error = self.error.clone().map(|error| {
            div()
                .id("error")
                .role(Role::Alert)
                .text_color(colors.destructive)
                .child(paragraph(error, None))
        });
        card(cx)
            .id("transfer-bar")
            .role(Role::Region)
            .aria_label(REGION_LABEL)
            .flex()
            .flex_col()
            .gap(px(8.0))
            .px(px(16.0))
            .py(px(12.0))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_x(px(16.0))
                    .gap_y(px(8.0))
                    .child(text(selected_label(count)).font_weight(FontWeight::MEDIUM))
                    .children(account)
                    .child(clear)
                    .children(picker),
            )
            .children(blocker.map(|blocker| note(blocker, cx)))
            .children(question)
            .children(error)
    }
}

fn note(words: impl Into<SharedString>, cx: &App) -> Div {
    paragraph(words, None)
        .type_xs()
        .text_color(colors(cx).muted_foreground)
}

impl Render for TransferBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bar = self.reveal.has_content().then(|| self.bar(window, cx));
        self.reveal.show(div().children(bar), window, cx)
    }
}

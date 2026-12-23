use super::config::{CLEAR, NO_DESTINATION, REGION_LABEL, selected_label};
use super::destination::{Origin, is_open};
use super::form::note;
use crate::components::button::pressable;
use crate::components::note_editor::NoteEditor;
use crate::components::panel::card;
use crate::components::reveal::Reveal;
use crate::components::text::{paragraph, text};
use crate::theme::colors;
use crate::viewport::Viewport;
use gpui::{
    Context, Entity, EventEmitter, FocusHandle, FontWeight, Pixels, Render, Role, SharedString,
    Window, div, prelude::*, px,
};
use oi_core::items::listed_item::ListedItem;
use oi_core::storage::types::{StorageUnit, TransferRequest};
use std::sync::Arc;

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
    pub(super) now: Move,
    pub(super) origin: Origin,
    pub(super) destination: String,
    confirming: bool,
    /// From the press on Confirm until the server has answered, whatever is selected by then.
    pub(super) submitting: bool,
    error: Option<SharedString>,
    /// For the note of the one selected item.
    note: Option<Entity<NoteEditor>>,
    reveal: Reveal,
    pub(super) move_button: FocusHandle,
    pub(super) confirm_button: FocusHandle,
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
            note: None,
            reveal: Reveal::default(),
            move_button: cx.focus_handle().tab_index(0).tab_stop(true),
            confirm_button: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }

    /// For a place among parts that stand `gap` apart, and not as the parts of a page do.
    pub fn in_gap(self, gap: Pixels) -> Self {
        Self {
            reveal: Reveal::in_gap(gap),
            ..self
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
        self.sync_note(&now.selected, cx);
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

    /// The editor belongs to one item: for another it starts over, also with a draft in it.
    fn sync_note(&mut self, selected: &[Arc<ListedItem>], cx: &mut Context<Self>) {
        let [item] = selected else {
            self.note = None;
            return;
        };
        match self.note.as_ref().filter(|note| note.read(cx).is_for(item)) {
            Some(note) => note.update(cx, |note, cx| note.set_item(item, cx)),
            None => self.note = Some(cx.new(|cx| NoteEditor::new(item, cx))),
        }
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

    /// Why nothing can move now.
    fn blocker(&self) -> Option<String> {
        self.origin.blocker(self.now.selected.len(), self.now.busy)
    }

    pub(super) fn ask(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.confirming = true;
        // The two buttons swap places, and the focus goes with them.
        window.focus(&self.confirm_button, cx);
        cx.notify();
    }

    pub(super) fn back(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.confirming = false;
        window.focus(&self.move_button, cx);
        cx.notify();
    }

    pub(super) fn submit(&mut self, cx: &mut Context<Self>) {
        let Origin {
            account_id: Some(account_id),
            from: Some(from),
        } = self.origin.clone()
        else {
            return;
        };
        // Everything is asked again here: the selection, the units and the account's own moves can
        // all have changed since the question was on screen.
        let is_ready = self.confirming && self.reveal.is_open() && self.can_go();
        if self.submitting || !is_ready || self.blocker().is_some() {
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

    fn bar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let is_wide = Viewport::of(window).is_small_up();
        let count = self.now.selected.len();
        let blocker = self.blocker();
        let is_blocked = blocker.is_some();
        let colors = colors(cx);
        let account = self.now.account_name.clone().map(|name| note(name, cx));
        let clear = pressable("clear", CLEAR, cx)
            .rounded_sm()
            .text_color(colors.muted_foreground)
            .hover(|style| style.text_color(colors.foreground))
            .child(text(CLEAR))
            .on_click(cx.listener(|_, _, _, cx| cx.emit(TransferBarEvent::Clear)));
        let picker = (!self.confirming).then(|| self.picker(is_blocked, is_wide, cx));
        let question = self
            .confirming
            .then(|| self.question(is_blocked, cx))
            .flatten();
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
            .children(self.note.clone())
            .children(blocker.map(|blocker| note(blocker, cx)))
            .children(question)
            .children(error)
    }
}

impl Render for TransferBar {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let bar = self.reveal.has_content().then(|| self.bar(window, cx));
        // On its way out the bar still says what it did last, and none of it can be pressed.
        let is_leaving = !self.reveal.is_open();
        let cover = is_leaving.then(|| div().absolute().inset_0().occlude());
        let content = div().relative().children(bar).children(cover);
        self.reveal.show(content, window, cx)
    }
}

use super::select::{SelectOption, matching};
use super::text::truncated;
use super::text_field::{FieldOptions, TextField, TextFieldEvent};
use crate::keys::{Dismiss, ListChoose, ListNext, ListPrevious, SEARCHED_LIST};
use crate::theme::{TypeScale, colors};
use gpui::{
    Anchor, AnchoredPositionMode, App, Bounds, Context, Deferred, Entity, EventEmitter, Focusable,
    IntoElement, Pixels, Render, Role, ScrollHandle, SharedString, Stateful, Subscription, Window,
    anchored, canvas, deferred, div, point, prelude::*, px,
};
use std::cell::Cell;
use std::rc::Rc;

const LIST_LABEL: &str = "Suggestions";
const MAX_LIST_HEIGHT: Pixels = px(240.0);
const GAP: Pixels = px(4.0);
const WINDOW_MARGIN: Pixels = px(8.0);
const PRIORITY: usize = 1;

/// A field that takes any text and lists known ones that contain it, like an `input` with a
/// `datalist`. The list opens when the user types or presses Down.
pub struct SuggestField {
    field: Entity<TextField>,
    suggestions: Rc<[SelectOption<()>]>,
    is_open: bool,
    active: Option<usize>,
    scroll: ScrollHandle,
    /// Where the field was last drawn.
    place: Rc<Cell<Bounds<Pixels>>>,
    _watch: Subscription,
}

/// What a [`SuggestField`] says is what its text field does, for a chosen suggestion too.
impl EventEmitter<TextFieldEvent> for SuggestField {}

impl SuggestField {
    pub fn new(
        options: FieldOptions,
        suggestions: &[SharedString],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let field = cx.new(|cx| TextField::new(options, "", window, cx));
        Self {
            _watch: cx.subscribe(&field, |this, _, event, cx| {
                this.is_open = matches!(event, TextFieldEvent::Changed(_));
                this.active = None;
                cx.emit(event.clone());
                cx.notify();
            }),
            field,
            suggestions: rows(suggestions),
            is_open: false,
            active: None,
            scroll: ScrollHandle::new(),
            place: Rc::default(),
        }
    }

    pub fn text(&self, cx: &App) -> SharedString {
        self.field.read(cx).text(cx)
    }

    pub fn set_text(&mut self, text: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.field
            .update(cx, |field, cx| field.set_text(text.to_owned(), window, cx));
        self.close(cx);
    }

    pub fn set_suggestions(&mut self, suggestions: &[SharedString], cx: &mut Context<Self>) {
        self.suggestions = rows(suggestions);
        self.active = None;
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        (self.is_open, self.active) = (false, None);
        cx.notify();
    }

    /// The places of the suggestions to list; none once the text is one of them.
    fn shown(&self, cx: &App) -> Vec<usize> {
        let text = self.text(cx);
        let shown = matching(&self.suggestions, &text);
        match shown[..] {
            [only] if self.suggestions[only].label == text => Vec::new(),
            _ => shown,
        }
    }

    fn step(&mut self, forwards: bool, cx: &mut Context<Self>) {
        let shown = self.shown(cx);
        if shown.is_empty() {
            return;
        }
        let last = shown.len() - 1;
        let row = self.active.filter(|_| self.is_open);
        let row = match (row, forwards) {
            (None, true) => 0,
            (None, false) => last,
            (Some(row), true) => (row + 1).min(last),
            (Some(row), false) => row.saturating_sub(1),
        };
        (self.is_open, self.active) = (true, Some(row));
        self.scroll.scroll_to_item(row);
        cx.notify();
    }

    fn choose(&mut self, index: usize, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.suggestions[index].label.clone();
        self.set_text(&text, window, cx);
        cx.emit(TextFieldEvent::Changed(text));
    }

    fn list(&self, shown: &[usize], cx: &Context<Self>) -> Deferred {
        let colors = colors(cx);
        let place = self.place.get();
        let rows = shown.iter().enumerate().map(|(row, index)| {
            let (label, index) = (self.suggestions[*index].label.clone(), *index);
            let is_active = self.active == Some(row);
            div()
                .id(("suggestion", index))
                .role(Role::ListBoxOption)
                .aria_label(label.clone())
                .aria_selected(is_active)
                .when(is_active, |row| {
                    row.aria_active_descendant().bg(colors.muted)
                })
                .flex_none()
                .rounded_sm()
                .px(px(8.0))
                .py(px(4.0))
                .cursor_pointer()
                .hover(|style| style.bg(colors.muted))
                .child(truncated(label))
                .on_click(cx.listener(move |this, _, window, cx| this.choose(index, window, cx)))
        });
        let list = div()
            .id("suggestions")
            .role(Role::ListBox)
            .aria_label(LIST_LABEL)
            .occlude()
            // The field keeps the focus through a click on the list.
            .on_mouse_down(gpui::MouseButton::Left, |_, window, _| {
                window.prevent_default();
            })
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close(cx)))
            .flex()
            .flex_col()
            .w(place.size.width)
            .max_h(MAX_LIST_HEIGHT)
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .rounded_md()
            .border_1()
            .border_color(colors.border_strong)
            .bg(colors.card)
            .p(px(4.0))
            .type_sm()
            .children(rows);
        let field = Bounds {
            origin: point(px(0.0), px(0.0)),
            size: place.size,
        };
        let anchored = anchored()
            .anchor(Anchor::TopLeft)
            .position_mode(AnchoredPositionMode::Local)
            .attach(field, Anchor::BottomLeft)
            .offset(point(px(0.0), GAP))
            .snap_to_window_with_margin(WINDOW_MARGIN)
            .child(list);
        deferred(anchored).with_priority(PRIORITY)
    }

    /// Up, Down and Enter reach the field's list from the field.
    fn with_keys(root: Stateful<gpui::Div>, cx: &Context<Self>) -> Stateful<gpui::Div> {
        root.key_context(SEARCHED_LIST)
            .on_action(cx.listener(|this, _: &ListNext, _, cx| this.step(true, cx)))
            .on_action(cx.listener(|this, _: &ListPrevious, _, cx| this.step(false, cx)))
            .on_action(cx.listener(|this, _: &ListChoose, window, cx| {
                let row = this.active.filter(|_| this.is_open);
                match row.and_then(|row| this.shown(cx).get(row).copied()) {
                    Some(index) => this.choose(index, window, cx),
                    // Enter belongs to the field then.
                    None => cx.propagate(),
                }
            }))
            .on_action(cx.listener(|this, _: &Dismiss, _, cx| {
                if this.is_open {
                    this.close(cx);
                } else {
                    cx.propagate();
                }
            }))
    }
}

fn rows(suggestions: &[SharedString]) -> Rc<[SelectOption<()>]> {
    let rows = suggestions.iter();
    rows.map(|words| SelectOption::new((), words.clone()))
        .collect()
}

impl Render for SuggestField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_focused = self.field.focus_handle(cx).is_focused(window);
        let shown = if self.is_open && is_focused {
            self.shown(cx)
        } else {
            Vec::new()
        };
        let list = (!shown.is_empty()).then(|| self.list(&shown, cx));
        let place = Rc::clone(&self.place);
        let measure = canvas(move |bounds, _, _| place.set(bounds), |_, (), _, _| {});
        let root = div().id("suggest-field").relative().w_full().min_w(px(0.0));
        // The list is placed by the field's top left corner, so it comes before it.
        Self::with_keys(root, cx)
            .children(list)
            .child(measure.absolute().size_full())
            .child(self.field.clone())
    }
}

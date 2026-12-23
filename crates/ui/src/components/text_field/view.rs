use super::config::{
    CLEAR, CLEAR_SIDE, CLEAR_SIZE, ERROR_GAP, FieldKind, FieldLook, FieldOptions, MASK,
    NARROW_HEIGHT, NARROW_TEXT_SIZE, TOOLBAR_HEIGHT,
};
use super::value::{length, may_become_number, shortened};
use crate::assets::icons;
use crate::components::bring_into_view::shown_on_focus;
use crate::components::button::{DISABLED_OPACITY, pressable, ring_shadow};
use crate::components::icon::icon;
use crate::components::text::{named, paragraph, truncated};
use crate::theme::{TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    App, Context, Div, Entity, EventEmitter, FocusHandle, Focusable, IntoElement, MouseButton,
    Render, Role, SharedString, Stateful, Subscription, Window, div, prelude::*, px,
};
use gpui_base::input::{Input, InputAccessibility, InputEvent, InputState};
use std::cell::Cell;
use std::rc::Rc;

/// What the user did. A change from code is not among it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TextFieldEvent {
    Changed(SharedString),
    /// Enter.
    Submitted,
}

/// One line of text the user can edit. The page keeps it as an entity and subscribes to it.
pub struct TextField {
    options: FieldOptions,
    editor: Entity<InputState>,
    disabled: bool,
    error: Option<SharedString>,
    /// The length of the text, for the check that runs while the editor changes.
    length: Rc<Cell<usize>>,
    /// The text as the page knows it.
    known: SharedString,
    _watch: Subscription,
}

impl EventEmitter<TextFieldEvent> for TextField {}

impl TextField {
    pub fn new(
        options: FieldOptions,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let text = text.into();
        let length = Rc::new(Cell::new(length(&text)));
        let known = text.clone();
        let editor = cx.new(|cx| editor(&options, text, Rc::clone(&length), window, cx));
        Self {
            _watch: cx.subscribe_in(&editor, window, Self::on_edit),
            options,
            editor,
            disabled: false,
            error: None,
            length,
            known,
        }
    }

    pub fn text(&self, cx: &App) -> SharedString {
        self.editor.read(cx).value()
    }

    /// The number in the field; `None` while there is none, or only a part of one.
    pub fn number(&self, cx: &App) -> Option<f64> {
        self.text(cx).parse().ok()
    }

    /// Replaces the text. It emits nothing, so it cannot answer itself.
    pub fn set_text(
        &mut self,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text = text.into();
        self.length.set(length(&text));
        self.known = text.clone();
        self.editor
            .update(cx, |editor, cx| editor.set_value(text, window, cx));
        cx.notify();
    }

    /// Empties the field, as the user would.
    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.editor
            .update(cx, |editor, cx| editor.clean(window, cx));
    }

    /// A disabled field shows its text and cannot have the focus.
    pub fn set_disabled(&mut self, disabled: bool, cx: &mut Context<Self>) {
        self.disabled = disabled;
        cx.notify();
    }

    /// What is wrong with the text. It stands below the field until it is set to `None`.
    pub fn set_error(&mut self, error: Option<SharedString>, cx: &mut Context<Self>) {
        self.error = error;
        cx.notify();
    }

    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        if !self.disabled {
            self.editor
                .update(cx, |editor, cx| editor.focus(window, cx));
        }
    }

    pub fn select_all(&self, window: &mut Window, cx: &mut App) {
        self.editor
            .update(cx, |editor, cx| editor.select_all(window, cx));
    }

    /// The editor itself, for what this type does not offer.
    pub fn editor(&self) -> &Entity<InputState> {
        &self.editor
    }

    fn on_edit(
        &mut self,
        editor: &Entity<InputState>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            InputEvent::Change => {
                let text = editor.read(cx).value();
                let fits = match self.options.max_length {
                    Some(max) => shortened(&text, max),
                    None => &text,
                };
                self.length.set(length(fits));
                if fits.len() < text.len() {
                    // This comes back as another change, which then fits.
                    let fits = SharedString::from(fits.to_owned());
                    editor.update(cx, |editor, cx| editor.replace_all(fits, window, cx));
                } else if text != self.known {
                    // The editor also reports edits that leave the text as it was, such as Enter.
                    self.known = text.clone();
                    cx.emit(TextFieldEvent::Changed(text));
                }
            }
            InputEvent::PressEnter { .. } => cx.emit(TextFieldEvent::Submitted),
            InputEvent::Focus | InputEvent::Blur => {}
        }
        cx.notify();
    }

    /// Without an editor there is nothing to focus, select or type in.
    fn disabled_text(&self, cx: &App) -> Div {
        let text = self.text(cx);
        if text.is_empty() {
            let placeholder = truncated(self.options.placeholder.clone());
            return placeholder.text_color(colors(cx).muted_foreground);
        }
        if self.options.kind == FieldKind::Hidden {
            return truncated(MASK.repeat(text.chars().count()));
        }
        truncated(text)
    }

    fn clear_button(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let colors = colors(cx);
        let clear = cx.listener(|this, _, window, cx| {
            this.clear(window, cx);
            this.focus(window, cx);
        });
        // The React field has the browser's own button, which Tab passes over too: Escape does it.
        pressable("clear", CLEAR, cx)
            .tab_stop(false)
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .size(CLEAR_SIDE)
            .rounded_sm()
            .hover(|style| style.bg(colors.muted))
            .child(named(&CLEAR.into()).child(icon(icons::X, CLEAR_SIZE, colors.muted_foreground)))
            .on_click(clear)
    }

    fn frame(&self, window: &Window, cx: &App) -> Div {
        let colors = colors(cx);
        let frame = named(&self.options.label)
            .flex()
            .w_full()
            .min_w(px(0.0))
            .items_center()
            .gap(px(4.0));
        let viewport = Viewport::of(window);
        let is_wide = viewport.is_medium_up();
        let in_size = |frame: Div| frame.when(!is_wide, |frame| frame.text_size(NARROW_TEXT_SIZE));
        let (frame, border) = match self.options.look {
            FieldLook::Bare => return in_size(shown_on_focus(frame).flex_1().h_full()),
            FieldLook::Toolbar => {
                let height = if viewport.is_small_up() {
                    TOOLBAR_HEIGHT
                } else {
                    NARROW_HEIGHT
                };
                let frame = frame.h(height).rounded_md().px(px(10.0)).bg(colors.card);
                (frame, colors.input)
            }
            FieldLook::Inline(height) => {
                let frame = frame.h(height).rounded(px(4.0)).px(px(8.0)).type_sm();
                (frame.bg(colors.background), colors.border)
            }
        };
        // A text field shows that it has the focus for the pointer too, like in a browser.
        let is_focused = !self.disabled && self.focus_handle(cx).is_focused(window);
        in_size(shown_on_focus(frame))
            .border_1()
            .border_color(match (&self.error, is_focused) {
                (Some(_), _) => colors.destructive,
                (None, true) => colors.accent_ink,
                (None, false) => border,
            })
            .when(is_focused, |frame| frame.shadow(ring_shadow(colors)))
    }
}

impl Focusable for TextField {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.editor.read(cx).presentation().focus_handle().clone()
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_clearable = self.options.kind == FieldKind::Search
            && !self.disabled
            && !self.editor.read(cx).value().is_empty();
        let clear = is_clearable.then(|| self.clear_button(cx));
        let frame = self.frame(window, cx);
        let frame = if self.disabled {
            let words = self.disabled_text(cx);
            frame.opacity(DISABLED_OPACITY).child(words)
        } else {
            frame
                .cursor_text()
                // The room around the words belongs to the field.
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        this.focus(window, cx);
                        cx.stop_propagation();
                        window.prevent_default();
                    }),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(0.0))
                        .child(Input::new(&self.editor)),
                )
                .children(clear)
        };
        let error = self.error.clone().map(|error| {
            div()
                .id("error")
                .role(Role::Alert)
                .aria_label(error.clone())
                .mt(ERROR_GAP)
                .type_xs()
                .text_color(colors(cx).destructive)
                .child(paragraph(error, None))
        });
        div()
            .id(("text-field", cx.entity_id()))
            .w_full()
            .min_w(px(0.0))
            .when(self.options.look == FieldLook::Bare, Styled::h_full)
            .child(frame)
            .children(error)
    }
}

fn editor(
    options: &FieldOptions,
    text: SharedString,
    current: Rc<Cell<usize>>,
    window: &mut Window,
    cx: &mut Context<InputState>,
) -> InputState {
    let (kind, max) = (options.kind, options.max_length);
    let role = match kind {
        FieldKind::Text => Role::TextInput,
        FieldKind::Search => Role::SearchInput,
        FieldKind::Number => Role::NumberInput,
        FieldKind::Hidden => Role::PasswordInput,
    };
    let accessibility = InputAccessibility::new(Some(role))
        .with_label(Some(options.label.clone()))
        .with_placeholder(Some(options.placeholder.clone()))
        .with_value_exposed(kind != FieldKind::Hidden);
    let mut editor = InputState::new(window, cx)
        .placeholder(options.placeholder.clone())
        .default_value(text)
        .masked(kind == FieldKind::Hidden)
        .validate(move |text, _| {
            // A full field takes no more letters. One long paste is let in here and cut afterwards.
            let is_full =
                max.is_some_and(|max| current.get() >= max && length(text) > current.get());
            !is_full && (kind != FieldKind::Number || may_become_number(text))
        });
    if kind == FieldKind::Search {
        editor = editor.clean_on_escape();
    }
    editor.set_accessibility(accessibility);
    editor
}

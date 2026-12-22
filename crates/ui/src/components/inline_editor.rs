use super::dialog::is_focus_lost;
use super::icon_button::IconButton;
use super::text::paragraph;
use super::text_field::{FieldLook, FieldOptions, TextField, TextFieldEvent};
use crate::assets::icons;
use crate::keys::Dismiss;
use crate::platform::{LocalFuture, RequestError};
use crate::theme::{TypeScale, colors};
use gpui::{
    App, Context, Div, Entity, FocusHandle, Focusable, IntoElement, Pixels, Render, Role,
    SharedString, Stateful, Subscription, Window, div, prelude::*, px,
};

const ICON_SIZE: f32 = 13.0;
pub const CANCEL: &str = "Cancel";

/// What an [`InlineEditor`] is for.
#[derive(Clone, Copy)]
pub struct EditorOptions {
    /// The names of the field and of the button that saves, for screen readers.
    pub label: &'static str,
    pub save: &'static str,
    pub placeholder: &'static str,
    pub max_length: usize,
    pub height: Pixels,
    /// The side of the two buttons.
    pub button_side: Pixels,
    pub max_width: Option<Pixels>,
    /// What to save of the text in the field, given what is saved already. `None` closes the editor
    /// without asking the server.
    pub change: fn(&str, &str) -> Option<String>,
}

type Save = Box<dyn Fn(String, &App) -> LocalFuture<Result<(), RequestError>>>;

/// A short text that is edited in its own place: Enter saves it and Escape does not. While it is
/// closed, the owner draws the button that opens it, with [`Self::button`] as its focus.
pub struct InlineEditor {
    options: EditorOptions,
    saved: SharedString,
    save: Save,
    field: Option<Entity<TextField>>,
    saving: bool,
    error: Option<SharedString>,
    button: FocusHandle,
    watch: Option<Subscription>,
}

impl InlineEditor {
    pub fn new(
        options: EditorOptions,
        saved: SharedString,
        save: impl Fn(String, &App) -> LocalFuture<Result<(), RequestError>> + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        Self {
            options,
            saved,
            save: Box::new(save),
            field: None,
            saving: false,
            error: None,
            button: cx.focus_handle().tab_index(0).tab_stop(true),
            watch: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.field.is_some()
    }

    pub fn is_saving(&self) -> bool {
        self.saving
    }

    /// The focus of the button that opens the editor, which gets it back afterwards.
    pub fn button(&self) -> &FocusHandle {
        &self.button
    }

    /// The text changed on the server. What the user is typing stays.
    pub fn set_saved(&mut self, saved: SharedString) {
        self.saved = saved;
    }

    pub fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let options = FieldOptions {
            placeholder: self.options.placeholder.into(),
            look: FieldLook::Inline(self.options.height),
            max_length: Some(self.options.max_length),
            ..FieldOptions::new(self.options.label)
        };
        let field = cx.new(|cx| TextField::new(options, self.saved.clone(), window, cx));
        field.update(cx, |field, cx| field.focus(window, cx));
        self.watch = Some(
            cx.subscribe_in(&field, window, |this, _, event, window, cx| {
                if *event == TextFieldEvent::Submitted {
                    this.confirm(window, cx);
                }
            }),
        );
        self.field = Some(field);
        self.error = None;
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(field) = self.field.take_if(|_| !self.saving) else {
            return;
        };
        self.watch = None;
        self.error = None;
        // A field that waits for the server cannot have the focus, so it may be nowhere by now.
        let had_focus = field.focus_handle(cx).is_focused(window) || is_focus_lost(window, cx);
        if had_focus {
            window.focus(&self.button, cx);
        }
        cx.notify();
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(field) = self.field.as_ref().filter(|_| !self.saving) else {
            return;
        };
        let text = field.read(cx).text(cx);
        match (self.options.change)(&text, &self.saved) {
            Some(change) => self.save(change, window, cx),
            None => self.close(window, cx),
        }
    }

    /// Asks the server to save `text`, whether or not the editor is open.
    pub fn save(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        self.saving = true;
        self.error = None;
        self.set_disabled(true, cx);
        let answer = (self.save)(text, cx);
        cx.spawn_in(window, async move |this, cx| {
            let answer = answer.await;
            // Without the page or the window there is nobody to tell.
            let _ = this.update_in(cx, |this, window, cx| this.finish(answer, window, cx));
        })
        .detach();
        cx.notify();
    }

    fn finish(
        &mut self,
        answer: Result<(), RequestError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.saving = false;
        match answer {
            Ok(()) => self.close(window, cx),
            Err(error) => {
                self.error = Some(error.to_string().into());
                self.set_disabled(false, cx);
                if let Some(field) = self.field.clone().filter(|_| is_focus_lost(window, cx)) {
                    field.update(cx, |field, cx| field.focus(window, cx));
                }
            }
        }
        cx.notify();
    }

    fn set_disabled(&self, disabled: bool, cx: &mut Context<Self>) {
        if let Some(field) = &self.field {
            field.update(cx, |field, cx| field.set_disabled(disabled, cx));
        }
    }

    /// What went wrong. The owner shows it while the editor is closed.
    pub fn error(&self, cx: &App) -> Option<Stateful<Div>> {
        let error = self.error.clone()?;
        let words = paragraph(error.clone(), None).type_xs();
        Some(
            div()
                .id("error")
                .role(Role::Alert)
                .aria_label(error)
                .min_w(px(0.0))
                .text_color(colors(cx).destructive)
                .child(words),
        )
    }

    fn button_beside(
        &self,
        id: &'static str,
        label: &'static str,
        drawing: &'static str,
        press: fn(&mut Self, &mut Window, &mut Context<Self>),
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let button = IconButton {
            label: label.into(),
            drawing,
            icon_size: ICON_SIZE,
            side: self.options.button_side,
            disabled: self.saving,
        };
        button.element(id, cx).when(!self.saving, |button| {
            button.on_click(cx.listener(move |this, _, window, cx| {
                cx.stop_propagation();
                press(this, window, cx);
            }))
        })
    }
}

impl Render for InlineEditor {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(field) = self.field.clone() else {
            return div().id("editor");
        };
        let place = div()
            .flex_1()
            .min_w(px(0.0))
            .when_some(self.options.max_width, Styled::max_w)
            .child(field);
        let save = self.button_beside("save", self.options.save, icons::CHECK, Self::confirm, cx);
        let cancel = self.button_beside("cancel", CANCEL, icons::X, Self::close, cx);
        div()
            .id("editor")
            .role(Role::Form)
            .w_full()
            .min_w(px(0.0))
            .on_action(cx.listener(|this, _: &Dismiss, window, cx| this.close(window, cx)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .child(place)
                    .child(save)
                    .child(cancel),
            )
            .children(self.error(cx).map(|error| error.mt(px(4.0))))
    }
}

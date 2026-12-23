//! Asks about a new version, in place of the system's message box that the Electron app had.

use super::button::{button, primary_button};
use super::dialog::{DialogOptions, close_dialog, open_dialog};
use super::text::{paragraph, text};
use crate::theme::{TypeScale, colors};
use futures::channel::oneshot;
use gpui::{
    App, Context, Div, FocusHandle, FontWeight, IntoElement, Pixels, Render, Role, SharedString,
    Window, div, prelude::*, px,
};

const WIDTH: Pixels = px(448.0);

#[derive(Clone, Debug)]
pub struct Question {
    pub title: SharedString,
    pub message: SharedString,
    pub detail: SharedString,
    pub accept: SharedString,
    pub dismiss: SharedString,
}

struct UpdateQuestion {
    words: Question,
    answer: Option<oneshot::Sender<()>>,
    /// The first button, which Enter presses.
    accept: FocusHandle,
}

/// The receiver gets something when the user accepts. It is cancelled when they do not.
pub fn ask(words: Question, window: &mut Window, cx: &mut App) -> oneshot::Receiver<()> {
    let (answer, answered) = oneshot::channel();
    let options = DialogOptions {
        role: Role::AlertDialog,
        ..DialogOptions::new(words.title.clone(), WIDTH)
    };
    open_dialog(options, window, cx, |window, cx| {
        let accept = cx.focus_handle();
        window.focus(&accept, cx);
        UpdateQuestion {
            words,
            answer: Some(answer),
            accept,
        }
    });
    answered
}

impl UpdateQuestion {
    fn accept(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(answer) = self.answer.take() {
            // Nobody waits any more when the app is about to end.
            let _ = answer.send(());
        }
        close_dialog(window, cx);
    }

    fn body(&self, cx: &Context<Self>) -> Div {
        let title = paragraph(self.words.title.clone(), None)
            .text_size(px(16.0))
            .line_height(px(24.0))
            .font_weight(FontWeight::SEMIBOLD);
        let detail = paragraph(self.words.detail.clone(), None);
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .p(px(20.0))
            .child(title)
            .child(paragraph(self.words.message.clone(), None).font_weight(FontWeight::MEDIUM))
            .child(
                div()
                    .type_sm()
                    .text_color(colors(cx).muted_foreground)
                    .child(detail),
            )
    }

    fn footer(&self, cx: &mut Context<Self>) -> Div {
        let (accept, dismiss) = (&self.words.accept, &self.words.dismiss);
        let dismiss = button("dismiss", dismiss.clone(), false, cx)
            .child(text(dismiss.clone()))
            .on_click(|_, window, cx| close_dialog(window, cx));
        let accept = primary_button("accept", accept.clone(), false, cx)
            .track_focus(&self.accept)
            .child(text(accept.clone()))
            .on_click(cx.listener(|this, _, window, cx| this.accept(window, cx)));
        div()
            .flex()
            .flex_wrap()
            .justify_end()
            .gap(px(8.0))
            .border_t_1()
            .border_color(colors(cx).border)
            .px(px(20.0))
            .py(px(12.0))
            .child(dismiss)
            .child(accept)
    }
}

impl Render for UpdateQuestion {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().child(self.body(cx)).child(self.footer(cx))
    }
}

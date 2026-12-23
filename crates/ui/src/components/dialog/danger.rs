use super::config::{BULLET, DANGER_WIDTH, ICON_SIZE, WORKING_OPACITY};
use super::layer::{DialogOptions, close_dialog, lock_dialog, open_dialog};
use crate::assets::icons;
use crate::components::button::{button, destructive_button};
use crate::components::checkbox::checkbox;
use crate::components::icon::icon;
use crate::components::text::{paragraph, text};
use crate::theme::{TypeScale, colors};
use gpui::{
    App, Context, Div, Entity, FontWeight, IntoElement, Render, Role, SharedString, Stateful,
    Subscription, Task, Window, div, prelude::*, px,
};

/// The words of a dialog that asks before something that cannot be undone.
#[derive(Clone, Debug)]
pub struct Confirmation {
    pub title: SharedString,
    pub warning: SharedString,
    /// What will happen, a line each.
    pub effects: Vec<SharedString>,
    /// The words beside the box that has to be ticked first.
    pub acknowledgement: SharedString,
    pub confirm: SharedString,
    /// In place of `confirm` while it happens.
    pub working: SharedString,
    pub cancel: SharedString,
}

/// Does what was confirmed. An error is shown in the dialog, which then stays open.
type OnConfirm = Box<dyn Fn(&mut Window, &mut App) -> Task<Result<(), SharedString>>>;

struct DangerDialog {
    words: Confirmation,
    on_confirm: OnConfirm,
    acknowledged: bool,
    /// Ends with the dialog. It cannot be closed before by the user.
    working: Option<Task<()>>,
    error: Option<SharedString>,
    /// What it is about went away while it happened, so it cannot be tried again.
    is_orphaned: bool,
    /// Watches what it is about.
    _owner: Option<Subscription>,
}

/// Asks, and runs `on_confirm` once the box is ticked and the red button pressed. The dialog closes
/// when that went well.
pub fn confirm_danger(
    words: Confirmation,
    window: &mut Window,
    cx: &mut App,
    on_confirm: impl Fn(&mut Window, &mut App) -> Task<Result<(), SharedString>> + 'static,
) {
    open_danger(words, window, cx, on_confirm, |_, _| None);
}

/// The same about something that `owner` shows, such as a row. When the owner goes away the dialog
/// does too, so nobody confirms what is no longer there. Under way, it stays until the outcome is
/// known.
pub fn confirm_danger_for<T: 'static>(
    owner: &Entity<T>,
    words: Confirmation,
    window: &mut Window,
    cx: &mut App,
    on_confirm: impl Fn(&mut Window, &mut App) -> Task<Result<(), SharedString>> + 'static,
) {
    open_danger(words, window, cx, on_confirm, |window, cx| {
        let watch =
            cx.observe_release_in(owner, window, |this: &mut DangerDialog, _, window, cx| {
                this.lose_owner(window, cx);
            });
        Some(watch)
    });
}

fn open_danger(
    words: Confirmation,
    window: &mut Window,
    cx: &mut App,
    on_confirm: impl Fn(&mut Window, &mut App) -> Task<Result<(), SharedString>> + 'static,
    watch: impl FnOnce(&mut Window, &mut Context<DangerDialog>) -> Option<Subscription>,
) {
    let options = DialogOptions {
        role: Role::AlertDialog,
        ..DialogOptions::new(words.title.clone(), DANGER_WIDTH)
    };
    open_dialog(options, window, cx, |window, cx| DangerDialog {
        words,
        on_confirm: Box::new(on_confirm),
        acknowledged: false,
        working: None,
        error: None,
        is_orphaned: false,
        _owner: watch(window, cx),
    });
}

impl DangerDialog {
    /// Whether the red button does anything.
    fn is_ready(&self) -> bool {
        self.acknowledged && self.working.is_none() && !self.is_orphaned
    }

    fn lose_owner(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.working.is_none() {
            close_dialog(window, cx);
        }
        self.is_orphaned = true;
        cx.notify();
    }

    fn confirm(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.is_ready() {
            return;
        }
        self.error = None;
        lock_dialog(true, cx);
        let work = (self.on_confirm)(window, cx);
        self.working = Some(cx.spawn_in(window, async move |this, cx| {
            let outcome = work.await;
            // Without a window there is nobody to tell.
            let _ = this.update_in(cx, |this, window, cx| this.finish(outcome, window, cx));
        }));
        cx.notify();
    }

    fn finish(
        &mut self,
        outcome: Result<(), SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.working = None;
        lock_dialog(false, cx);
        match outcome {
            Ok(()) => close_dialog(window, cx),
            Err(error) => self.error = Some(error),
        }
        cx.notify();
    }

    fn acknowledge(&mut self, acknowledged: bool, cx: &mut Context<Self>) {
        if self.working.is_none() {
            self.acknowledged = acknowledged;
            cx.notify();
        }
    }

    fn acknowledgement(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let words = self.words.acknowledgement.clone();
        let toggle = cx.listener(|this, ticked: &bool, _, cx| this.acknowledge(*ticked, cx));
        let ticked = self.acknowledged;
        div()
            .id("acknowledgement")
            .flex()
            .items_center()
            .gap(px(8.0))
            .type_sm()
            .cursor_pointer()
            .when(self.working.is_some(), |row| row.opacity(WORKING_OPACITY))
            .child(checkbox("tick", ticked.into(), words.clone(), toggle, cx))
            .child(paragraph(words, None).min_w(px(0.0)))
            .on_click(cx.listener(move |this, _, _, cx| this.acknowledge(!ticked, cx)))
    }

    fn body(&self, cx: &mut Context<Self>) -> Div {
        let colors = colors(cx);
        let title = paragraph(self.words.title.clone(), None)
            .text_size(px(16.0))
            .line_height(px(24.0))
            .font_weight(FontWeight::SEMIBOLD);
        let effects = self.words.effects.iter().map(|effect| {
            div()
                .flex()
                .gap(px(8.0))
                .child(div().flex_none().w(px(12.0)).text_right().child(BULLET))
                .child(paragraph(effect.clone(), None).min_w(px(0.0)))
        });
        let error = self.error.clone().map(|error| {
            div()
                .id("error")
                .role(Role::Alert)
                .aria_label(error.clone())
                .type_sm()
                .text_color(colors.destructive)
                .child(paragraph(error, None))
        });
        div()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .p(px(20.0))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(icon(icons::WARNING, ICON_SIZE, colors.destructive))
                    .child(title.min_w(px(0.0))),
            )
            .child(paragraph(self.words.warning.clone(), None).font_weight(FontWeight::MEDIUM))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .type_sm()
                    .text_color(colors.muted_foreground)
                    .children(effects),
            )
            .child(self.acknowledgement(cx))
            .children(error)
    }

    fn footer(&self, cx: &mut Context<Self>) -> Div {
        let is_working = self.working.is_some();
        let (confirm, cancel) = (&self.words.confirm, &self.words.cancel);
        let words = if is_working {
            &self.words.working
        } else {
            confirm
        };
        let cancel = button("cancel", cancel.clone(), is_working, cx)
            .child(text(cancel.clone()))
            .when(!is_working, |button| {
                button.on_click(|_, window, cx| close_dialog(window, cx))
            });
        let is_ready = self.is_ready();
        let confirm = destructive_button("confirm", words.clone(), !is_ready, cx)
            .child(text(words.clone()))
            .when(is_working, |button| button.opacity(WORKING_OPACITY))
            .when(is_ready, |button| {
                button.on_click(cx.listener(|this, _, window, cx| this.confirm(window, cx)))
            });
        div()
            .flex()
            .flex_wrap()
            .justify_end()
            .gap(px(8.0))
            .border_t_1()
            .border_color(colors(cx).border)
            .px(px(20.0))
            .py(px(12.0))
            .child(cancel)
            .child(confirm)
    }
}

impl Render for DangerDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().child(self.body(cx)).child(self.footer(cx))
    }
}

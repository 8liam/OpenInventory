use super::button::button;
use super::dialog::{Confirmation, confirm_danger_for};
use super::text::{named, text};
use crate::state::{AppState, activate_terminal};
use gpui::{App, Context, Entity, IntoElement, Render, SharedString, Window, prelude::*};
use oi_core::accounts::account_names::account_name;
use oi_core::copy::terminal;
use oi_core::storage::types::ActivateTerminalRequest;

/// Asks before it activates a Terminal, which cannot be undone, and activates it once confirmed.
/// `owner` is the view that offers it. When that goes away, so does the question.
pub fn confirm_activation<T: 'static>(
    app: &Entity<AppState>,
    owner: &Entity<T>,
    request: ActivateTerminalRequest,
    name: &str,
    window: &mut Window,
    cx: &mut App,
) {
    // The list may be of all accounts, so with a choice of them the question says which.
    let accounts = app.read(cx).accounts();
    let mut among_several = accounts.iter().filter(|_| accounts.len() > 1);
    let account = among_several.find(|account| account.account.steam_id == request.account_id);
    let title = match account {
        Some(account) => terminal::confirm_title_for(name, account_name(account)),
        None => terminal::confirm_title(name),
    };
    let words = Confirmation {
        title: title.into(),
        warning: terminal::CONFIRM_WARNING.into(),
        effects: terminal::CONFIRM_EFFECTS.map(Into::into).to_vec(),
        acknowledgement: terminal::CONFIRM_CHECKBOX.into(),
        confirm: terminal::CONFIRM_BUTTON.into(),
        working: terminal::WORKING.into(),
        cancel: terminal::CANCEL.into(),
    };
    confirm_danger_for(owner, words, window, cx, move |_, cx| {
        let answer = activate_terminal(&request, cx);
        cx.spawn(async move |_| answer.await.map_err(|error| error.to_string().into()))
    });
}

/// The button of one sealed Terminal.
pub struct TerminalActivate {
    app: Entity<AppState>,
    request: ActivateTerminalRequest,
    name: SharedString,
}

impl TerminalActivate {
    pub fn new(
        app: Entity<AppState>,
        request: ActivateTerminalRequest,
        name: SharedString,
    ) -> Self {
        Self { app, request, name }
    }
}

impl Render for TerminalActivate {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let button = button("activate", terminal::ACTIVATE, false, cx)
            .child(text(terminal::ACTIVATE))
            .on_click(cx.listener(|this, _, window, cx| {
                let request = this.request.clone();
                confirm_activation(&this.app, &cx.entity(), request, &this.name, window, cx);
            }));
        // Terminals share their names and the words of the button, so a test needs the id.
        named(&format!("{} {}", terminal::ACTIVATE, self.request.id).into()).child(button)
    }
}

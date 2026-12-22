use super::button::ghost_button;
use super::dialog::{DialogOptions, close_dialog, fall_back_to, open_dialog};
use super::login_card::{LoginCard, Purpose};
use super::text::text;
use crate::state::{AppState, SignInOutcome, cancel_sign_in};
use gpui::{
    App, Context, Entity, IntoElement, Pixels, Render, Subscription, Window, div, prelude::*, px,
};
use oi_core::copy::accounts::CANCEL;
use oi_core::storage::types::AuthStatus;

const WIDTH: Pixels = px(416.0);

/// The sign-in over the page. It closes by itself when the sign-in is done, and the page then says
/// how it went. Closing it before that calls the sign-in off.
struct AddAccountDialog {
    app: Entity<AppState>,
    card: Entity<LoginCard>,
    target: Option<String>,
    /// The sign-in that was the last one when the dialog opened. Another one is this dialog's.
    earlier: Option<u64>,
    is_done: bool,
    _watch: Subscription,
}

/// Opens the sign-in for a new account, or for the one with the id `target` again.
pub fn open_sign_in(
    app: &Entity<AppState>,
    target: Option<String>,
    window: &mut Window,
    cx: &mut App,
) {
    app.update(cx, AppState::dismiss_sign_in);
    let purpose = target.clone().map_or(Purpose::AddAccount, Purpose::Again);
    let options = DialogOptions::new(purpose.title(app.read(cx)), WIDTH);
    let app = app.clone();
    open_dialog(options, window, cx, |window, cx| {
        AddAccountDialog::new(app, purpose, target, window, cx)
    });
}

impl AddAccountDialog {
    fn new(
        app: Entity<AppState>,
        purpose: Purpose,
        target: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.on_release(Self::call_off).detach();
        let last = app.read(cx).last_login();
        Self {
            earlier: last.map(|login| login.sequence),
            _watch: cx.observe_in(&app, window, |this, _, window, cx| this.sync(window, cx)),
            card: cx.new(|cx| LoginCard::new(app.clone(), purpose, cx)),
            app,
            target,
            is_done: false,
        }
    }

    fn sync(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let last = self.app.read(cx).last_login();
        let Some(login) = last.filter(|login| Some(login.sequence) != self.earlier) else {
            return;
        };
        if self.is_done {
            return;
        }
        let focus = cx.focus_handle();
        let outcome = SignInOutcome {
            steam_id: login.steam_id.clone(),
            added: login.added,
            target: self.target.clone(),
            focus: focus.clone(),
        };
        self.is_done = true;
        self.app
            .update(cx, |app, cx| app.announce_sign_in(outcome, cx));
        // The button that opened the dialog goes away when it was about a broken account.
        fall_back_to(focus, cx);
        close_dialog(window, cx);
    }

    /// The dialog is gone. Whatever it left behind on the server would show up in the next one.
    fn call_off(&mut self, cx: &mut App) {
        let is_under_way = match self.app.read(cx).login().status() {
            AuthStatus::QrPending | AuthStatus::Connecting | AuthStatus::Error => true,
            AuthStatus::SignedOut | AuthStatus::Idle | AuthStatus::Ready => {
                self.card.read(cx).is_starting()
            }
        };
        if is_under_way && !self.is_done {
            cancel_sign_in(cx);
        }
    }
}

impl Render for AddAccountDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let cancel = ghost_button("cancel", CANCEL, cx)
            .h(px(32.0))
            .px(px(12.0))
            .child(text(CANCEL))
            .on_click(|_, window, cx| close_dialog(window, cx));
        div()
            .flex()
            .flex_col()
            .gap(px(16.0))
            .p(px(24.0))
            .child(self.card.clone())
            .child(cancel.self_end())
    }
}

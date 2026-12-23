use super::add_account_dialog::open_sign_in;
use super::button::small_button;
use super::text::{paragraph, text};
use crate::state::{AccountAction, ActionState, AppState};
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, Entity, Role, SharedString, Stateful, div, prelude::*, px};
use oi_core::copy::accounts::{RECONNECT, RECONNECTING, SIGN_IN_AGAIN};

/// What went wrong with an account, in small red letters.
pub fn account_problem(id: &'static str, message: SharedString, cx: &App) -> Stateful<Div> {
    paragraph(message.clone(), None)
        .id(id)
        .role(Role::Alert)
        .aria_label(message)
        .type_xs()
        .text_color(colors(cx).destructive)
}

/// The two ways to fix a broken account: try its saved login again, or sign in anew.
pub fn account_actions(id: &str, app: &Entity<AppState>, cx: &App) -> Div {
    let action = app.read(cx).action(AccountAction::Reconnect, id);
    let busy = matches!(action, Some(ActionState::Running));
    let failure = match action {
        Some(ActionState::Failed(message)) => Some(message.clone()),
        Some(ActionState::Running) | None => None,
    };
    let label = if busy { RECONNECTING } else { RECONNECT };
    let reconnect = {
        let (id, app) = (id.to_owned(), app.clone());
        small_button(format!("reconnect-{id}"), label, busy, cx)
            .child(text(label))
            .when(!busy, |button| {
                button.on_click(move |_, _, cx| {
                    app.update(cx, |app, cx| app.act(AccountAction::Reconnect, &id, cx));
                })
            })
    };
    let sign_in = {
        let (id, app) = (id.to_owned(), app.clone());
        small_button(format!("sign-in-{id}"), SIGN_IN_AGAIN, false, cx)
            .child(text(SIGN_IN_AGAIN))
            .on_click(move |_, window, cx| open_sign_in(&app, Some(id.clone()), window, cx))
    };
    let buttons = div().flex().flex_wrap().gap(px(8.0));
    div()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(buttons.child(reconnect).child(sign_in))
        .children(failure.map(|message| account_problem("reconnect-failed", message, cx)))
}

use super::button::small_button;
use super::panel::card;
use super::status_dot::status_dot;
use super::text::{paragraph, text};
use crate::state::{AccountAction, ActionState, AppState};
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, Entity, FontWeight, SharedString, div, prelude::*, px};
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::{CONNECTING, RECONNECT, RECONNECTING, not_ready_title};
use oi_core::storage::types::{AccountState, AuthState};

/// Stands in for a page while its account isn't connected: progress, or what went wrong and what
/// to do.
pub fn account_status(account: &AccountState, app: &Entity<AppState>, cx: &App) -> Div {
    let colors = colors(cx);
    let auth = &account.snapshot.auth;
    let title = div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(status_dot(auth.status(), cx))
        .child(text(not_ready_title(account_name(account))).font_weight(FontWeight::MEDIUM));
    let card = card(cx).p(px(16.0)).child(title);
    let line = |words: String, color| paragraph(words, None).mt(px(8.0)).text_color(color);
    match auth {
        AuthState::Error { message } => card
            .child(line(message.clone(), colors.destructive))
            .child(reconnect(&account.account.steam_id, app, cx)),
        AuthState::Connecting { detail } => {
            card.child(line(detail.clone(), colors.muted_foreground))
        }
        _ => card.child(line(CONNECTING.to_owned(), colors.muted_foreground)),
    }
}

/// Tries the saved login again. Signing in anew needs the QR dialog, which is not ported yet.
fn reconnect(id: &str, app: &Entity<AppState>, cx: &App) -> Div {
    let action = app.read(cx).action(AccountAction::Reconnect, id);
    let busy = matches!(action, Some(ActionState::Running));
    let failure = match action {
        Some(ActionState::Failed(message)) => Some(message.clone()),
        Some(ActionState::Running) | None => None,
    };
    let label = if busy { RECONNECTING } else { RECONNECT };
    let (id, app) = (id.to_owned(), app.clone());
    let button = small_button(format!("reconnect-{id}"), label, busy, cx)
        .child(text(label))
        .when(!busy, |button| {
            button.on_click(move |_, _, cx| {
                app.update(cx, |app, cx| app.act(AccountAction::Reconnect, &id, cx));
            })
        });
    let failure = failure.map(|message: SharedString| {
        let words = paragraph(message, None).type_xs();
        words.text_color(colors(cx).destructive)
    });
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(px(8.0))
        .mt(px(12.0))
        .child(button)
        .children(failure)
}

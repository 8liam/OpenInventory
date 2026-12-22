use super::account_actions::account_actions;
use super::panel::card;
use super::status_dot::status_dot;
use super::text::{paragraph, text};
use crate::state::AppState;
use crate::theme::colors;
use gpui::{App, Div, Entity, FontWeight, div, prelude::*, px};
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::{CONNECTING, not_ready_title};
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
            .child(account_actions(&account.account.steam_id, app, cx).mt(px(12.0))),
        AuthState::Connecting { detail } => {
            card.child(line(detail.clone(), colors.muted_foreground))
        }
        _ => card.child(line(CONNECTING.to_owned(), colors.muted_foreground)),
    }
}

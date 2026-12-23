use super::button::button;
use super::panel::card;
use super::status_dot::status_dot;
use super::text::{paragraph, text, truncated};
use crate::state::{AppState, Route};
use crate::theme::colors;
use gpui::{App, Div, Entity, FontWeight, div, prelude::*, px};
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::{CHOOSE_ONE_TITLE, choose_one_body};

/// Asks for an account on a page that acts on exactly one, while all of them are in view.
pub fn choose_account(route: Route, app: &Entity<AppState>, cx: &App) -> Div {
    let accounts = app.read(cx).accounts().iter().map(|account| {
        let (name, id) = (account_name(account), account.account.steam_id.clone());
        let app = app.clone();
        button(format!("choose-{id}"), name.to_owned(), false, cx)
            .max_w_full()
            .min_w(px(0.0))
            .child(status_dot(account.snapshot.auth.status(), cx))
            .child(truncated(name.to_owned()))
            .on_click(move |_, _, cx| app.update(cx, |app, cx| app.select_account(&id, cx)))
    });
    let accounts: Vec<_> = accounts.collect();
    card(cx)
        .p(px(16.0))
        .child(text(CHOOSE_ONE_TITLE).font_weight(FontWeight::MEDIUM))
        .child(
            paragraph(choose_one_body(route.path()), None)
                .mt(px(8.0))
                .text_color(colors(cx).muted_foreground),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.0))
                .mt(px(12.0))
                .children(accounts),
        )
}

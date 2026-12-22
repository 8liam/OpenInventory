use super::icon::icon;
use super::load_error::{band, retry_button};
use super::text::paragraph;
use crate::assets::icons;
use crate::state::{AccountAction, ActionState, AppState};
use crate::theme::colors;
use gpui::{App, Div, Entity, Stateful, div, prelude::*, px};
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::banner_for;

const ICON_SIZE: f32 = 14.0;

/// A banner for every account whose CS2 session failed (e.g. the game is running elsewhere).
pub fn sync_errors(app: &Entity<AppState>, cx: &App) -> Vec<Stateful<Div>> {
    let state = app.read(cx);
    let named = state.accounts().len() > 1;
    let banner = |account: &oi_core::storage::types::AccountState| {
        let error = account.snapshot.sync_error.as_ref();
        let error = error.filter(|error| !error.is_empty())?;
        let message = if named {
            banner_for(account_name(account), error)
        } else {
            error.clone()
        };
        let id = account.account.steam_id.clone();
        let running = state.action(AccountAction::Resync, &id);
        let busy = matches!(running, Some(ActionState::Running)) || account.snapshot.loading_units;
        let app = app.clone();
        let retry = retry_button(
            format!("resync-{id}"),
            busy,
            move |_, _, cx| app.update(cx, |app, cx| app.act(AccountAction::Resync, &id, cx)),
            cx,
        );
        let cross = icon(icons::CIRCLE_X, ICON_SIZE, colors(cx).destructive);
        let words = div()
            .flex()
            .flex_1()
            .min_w(px(0.0))
            .items_start()
            .gap(px(8.0))
            .child(cross.mt(px(2.0)))
            .child(paragraph(message.clone(), None).min_w(px(0.0)));
        Some(
            band("sync-error", cx)
                .aria_label(message)
                .child(words)
                .child(retry),
        )
    };
    state.accounts().iter().filter_map(banner).collect()
}

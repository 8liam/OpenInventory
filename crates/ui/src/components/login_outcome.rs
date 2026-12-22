use super::button::{focus_ring, ghost_button, small_button};
use super::icon::icon;
use super::text::{paragraph, text};
use crate::assets::icons;
use crate::state::{AppState, Scope};
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, Entity, Role, SharedString, Stateful, div, prelude::*, px};
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::outcome;

const ICON_SIZE: f32 = 14.0;

/// Says how the last sign-in from the dialog went, with a way to the account that signed in.
pub fn login_outcome(app: &Entity<AppState>, cx: &App) -> Option<Stateful<Div>> {
    let state = app.read(cx);
    let done = state.sign_in_outcome()?;
    let name = account_name(state.account(&done.steam_id)?);
    let target = done.target.as_deref().filter(|id| *id != done.steam_id);
    let target = target.and_then(|id| state.account(id)).map(account_name);
    let message: SharedString = match target {
        Some(target) => outcome::other_account(name, target),
        None if done.added => outcome::added(name),
        None => outcome::reconnected(name),
    }
    .into();
    let colors = colors(cx);
    let (drawing, ink) = if target.is_some() {
        (icons::WARNING, colors.warning)
    } else {
        (icons::CIRCLE_CHECK, colors.success)
    };
    let is_in_view = state.scope() == Some(Scope::One(done.steam_id.clone()));
    let view = (!is_in_view).then(|| {
        let label = outcome::switch_to(name);
        let (id, app) = (done.steam_id.clone(), app.clone());
        small_button("view-account", label.clone(), false, cx)
            .child(text(label))
            .on_click(move |_, _, cx| {
                app.update(cx, |app, cx| {
                    app.select_account(&id, cx);
                    app.dismiss_sign_in(cx);
                });
            })
    });
    let app = app.clone();
    let dismiss = ghost_button("dismiss-outcome", outcome::DISMISS, cx)
        .h(px(28.0))
        .px(px(8.0))
        .type_xs()
        .child(text(outcome::DISMISS))
        .on_click(move |_, _, cx| app.update(cx, AppState::dismiss_sign_in));
    let words = div()
        .flex()
        .min_w(px(0.0))
        .items_center()
        .gap(px(8.0))
        .child(icon(drawing, ICON_SIZE, ink))
        .child(paragraph(message.clone(), None).min_w(px(0.0)));
    let banner = div()
        .id("login-outcome")
        .role(Role::Status)
        .aria_label(message)
        .track_focus(&done.focus.clone().tab_index(0).tab_stop(false))
        .flex()
        .flex_none()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .border_y_1()
        .border_color(colors.border_strong)
        .py(px(12.0))
        .child(words)
        .child(div().flex().gap(px(8.0)).children(view).child(dismiss));
    Some(focus_ring(banner, colors))
}

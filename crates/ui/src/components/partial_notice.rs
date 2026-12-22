use super::account_actions::account_actions;
use super::button::pressable;
use super::icon::icon;
use super::text::{paragraph, text};
use crate::assets::icons;
use crate::state::{AppState, Route};
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, Entity, FontWeight, Role, Stateful, div, prelude::*, px};
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::{PARTIAL_SETTINGS, partial_notice as notice};
use oi_core::storage::types::AuthStatus;

const ICON_SIZE: f32 = 14.0;
const BORDER_SHARE: f32 = 0.4;
const FILL_SHARE: f32 = 0.05;

/// A button that looks like a link, to where every account can be fixed.
fn settings_link(app: &Entity<AppState>, cx: &App) -> Stateful<Div> {
    let muted = colors(cx).muted;
    let app = app.clone();
    pressable("open-settings", PARTIAL_SETTINGS, cx)
        .role(Role::Link)
        .flex()
        .flex_none()
        .h(px(28.0))
        .items_center()
        .rounded_md()
        .px(px(10.0))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .hover(|style| style.bg(muted).underline())
        .child(text(PARTIAL_SETTINGS))
        .on_click(move |_, _, cx| app.update(cx, |app, cx| app.open(Route::Settings, cx)))
}

/// Says which accounts in view are left out because they are not connected. A single broken one can
/// be fixed right here; otherwise each has its own buttons in the settings.
pub fn partial_notice(app: &Entity<AppState>, cx: &App) -> Option<Stateful<Div>> {
    let accounts = app.read(cx).scoped_accounts();
    let waiting: Vec<_> = accounts
        .into_iter()
        .filter(|account| account.snapshot.auth.status() != AuthStatus::Ready)
        .collect();
    let names: Vec<&str> = waiting
        .iter()
        .map(|account| account_name(account))
        .collect();
    if names.is_empty() {
        return None;
    }
    let fix = match waiting[..] {
        [only] if only.snapshot.auth.status() == AuthStatus::Error => {
            Some(account_actions(&only.account.steam_id, app, cx))
        }
        _ => None,
    };
    let warning = colors(cx).warning;
    let message = notice(&names);
    let banner = div()
        .id("partial")
        .role(Role::Status)
        .aria_label(message.clone())
        .flex()
        .flex_none()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(12.0))
        .gap_y(px(8.0))
        .rounded_md()
        .border_1()
        .border_color(warning.opacity(BORDER_SHARE))
        .bg(warning.opacity(FILL_SHARE))
        .px(px(12.0))
        .py(px(8.0))
        .type_xs()
        .child(
            div()
                .flex()
                .min_w(px(0.0))
                .items_center()
                .gap(px(8.0))
                .child(icon(icons::WARNING, ICON_SIZE, warning))
                .child(paragraph(message, None).min_w(px(0.0))),
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap(px(8.0))
                .children(fix)
                .child(settings_link(app, cx)),
        );
    Some(banner)
}

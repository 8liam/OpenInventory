use super::icon::icon;
use super::text::paragraph;
use crate::assets::icons;
use crate::state::AppState;
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, Role, Stateful, div, prelude::*, px};
use oi_core::accounts::account_names::account_name;
use oi_core::copy::accounts::partial_notice as notice;
use oi_core::storage::types::AuthStatus;

const ICON_SIZE: f32 = 14.0;
const BORDER_SHARE: f32 = 0.4;
const FILL_SHARE: f32 = 0.05;

/// Says which accounts in view are left out because they are not connected.
pub fn partial_notice(app: &AppState, cx: &App) -> Option<Stateful<Div>> {
    let accounts = app.scoped_accounts();
    let waiting = accounts
        .iter()
        .filter(|account| account.snapshot.auth.status() != AuthStatus::Ready);
    let names: Vec<&str> = waiting.map(|account| account_name(account)).collect();
    if names.is_empty() {
        return None;
    }
    let warning = colors(cx).warning;
    let message = notice(&names);
    let banner = div()
        .id("partial")
        .role(Role::Status)
        .aria_label(message.clone())
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.0))
        .rounded_md()
        .border_1()
        .border_color(warning.opacity(BORDER_SHARE))
        .bg(warning.opacity(FILL_SHARE))
        .px(px(12.0))
        .py(px(8.0))
        .type_xs()
        .child(icon(icons::WARNING, ICON_SIZE, warning))
        .child(paragraph(message, None).flex_1().min_w(px(0.0)));
    Some(banner)
}

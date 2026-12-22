use crate::theme::colors;
use gpui::{App, Div, div, prelude::*, px};
use oi_core::storage::types::AuthStatus;

/// A coloured dot for an account's connection. The status is always written out beside it.
/// Anything still on its way to connected is amber.
pub fn status_dot(status: AuthStatus, cx: &App) -> Div {
    let colors = colors(cx);
    let color = match status {
        AuthStatus::Ready => colors.success,
        AuthStatus::Error => colors.destructive,
        AuthStatus::Idle
        | AuthStatus::Connecting
        | AuthStatus::QrPending
        | AuthStatus::SignedOut => colors.warning,
    };
    div().flex_none().size(px(6.0)).rounded_full().bg(color)
}

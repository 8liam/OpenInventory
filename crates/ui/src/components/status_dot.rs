use crate::theme::colors;
use gpui::{App, Div, Pixels, div, prelude::*, px};
use oi_core::storage::types::AuthStatus;

const LIVE_SIDE: Pixels = px(7.0);
const UNLIT_OPACITY: f32 = 0.35;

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

/// The accent's dot for something that is running now. It blinks between lit and not; the caller
/// has the clock.
pub fn live_dot(is_lit: bool, cx: &App) -> Div {
    let colors = colors(cx);
    div()
        .flex_none()
        .size(LIVE_SIDE)
        .rounded_full()
        .border_1()
        .border_color(colors.accent_edge)
        .bg(colors.accent)
        .when(!is_lit, |dot| dot.opacity(UNLIT_OPACITY))
}

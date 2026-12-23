use super::button::small_button;
use super::icon::icon;
use super::text::{paragraph, text};
use crate::assets::icons;
use crate::platform::{host, local_date_time};
use crate::state::AppState;
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, Entity, Role, Stateful, div, prelude::*, px};
use oi_core::utils::format::format_relative_time;

const ICON_SIZE: f32 = 14.0;
const RECONNECTING: &str = "Lost the live connection to the local server. Reconnecting…";
const REFRESH_FAILED: &str = "Couldn't refresh this page.";
const RETRY: &str = "Retry now";

/// Says how old the data on screen is.
fn showing_since(time: &str, relative: &str) -> String {
    format!("Showing data from {time} ({relative}).")
}

/// Says when the screen shows old data: the live stream dropped, or a refresh failed while the
/// last good data stays up. Retry reconnects and refetches at once without blanking anything.
pub fn stale_banner(app: &Entity<AppState>, cx: &App) -> Option<Stateful<Div>> {
    let state = app.read(cx);
    let reconnecting = state.is_reconnecting();
    if !reconnecting && state.stale_loads().is_empty() {
        return None;
    }
    let colors = colors(cx);
    let loads = state.stale_loads().iter().map(|load| load.last_success_at);
    let snapshot = state.last_snapshot_at().filter(|_| reconnecting);
    let mut message = String::from(if reconnecting {
        RECONNECTING
    } else {
        REFRESH_FAILED
    });
    if let Some(since) = loads.chain(snapshot).min() {
        let relative = format_relative_time(since, host(cx).now_ms());
        message.push(' ');
        message.push_str(&showing_since(&local_date_time(since, cx), &relative));
    }
    let app = app.clone();
    let retry = move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut App| {
        let refreshes: Vec<_> = app.update(cx, |app, cx| {
            if app.is_reconnecting() {
                app.retry_connection(cx);
            }
            let loads = app.stale_loads().iter();
            loads.map(|load| load.refresh.clone()).collect()
        });
        for refresh in refreshes {
            refresh(cx);
        }
    };
    let banner = div()
        .id("stale")
        .role(Role::Status)
        .aria_label(message.clone())
        .flex()
        .flex_none()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(12.0))
        .gap_y(px(8.0))
        .border_y_1()
        .border_color(colors.border_strong)
        .py(px(10.0))
        .type_xs()
        .child(
            div()
                .flex()
                .flex_1()
                .min_w(px(0.0))
                .items_center()
                .gap(px(8.0))
                .child(icon(icons::CLOUD_OFF, ICON_SIZE, colors.warning))
                .child(paragraph(message, None).min_w(px(0.0))),
        )
        .child(
            small_button("retry-stale", RETRY, false, cx)
                .child(icon(icons::REFRESH, ICON_SIZE, colors.foreground))
                .child(text(RETRY))
                .on_click(retry),
        );
    Some(banner)
}

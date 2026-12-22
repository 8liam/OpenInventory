use super::button::primary_button;
use super::icon::icon;
use super::logo::{TIGHT, logo};
use super::panel::card;
use super::spaced_text::spaced;
use super::text::{paragraph, text};
use crate::assets::icons;
use crate::platform::host;
use crate::state::AppState;
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, Entity, FontWeight, Pixels, div, prelude::*, px};
use oi_core::storage::types::SnapshotConnection;

const RETRY: &str = "Try again";
const RELOAD: &str = "Reload page";
const ICON_SIZE: f32 = 14.0;
const CARD_WIDTH: Pixels = px(384.0);

/// The first-load states that get a "can't reach the server" screen instead of a skeleton.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Problem {
    Disconnected,
    Incompatible,
}

impl Problem {
    pub const fn of(connection: SnapshotConnection) -> Option<Self> {
        match connection {
            SnapshotConnection::Disconnected => Some(Self::Disconnected),
            SnapshotConnection::Incompatible => Some(Self::Incompatible),
            SnapshotConnection::Connecting
            | SnapshotConnection::Open
            | SnapshotConnection::Reconnecting => None,
        }
    }

    /// The title, the body and the button of the card.
    pub const fn copy(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Disconnected => (
                "Can't reach the OpenInventory server",
                "The page couldn't open its live connection. Check that the server is running, then try again.",
                RETRY,
            ),
            Self::Incompatible => (
                "This page doesn't match the server",
                "The server sent data this version of the page can't read. Reload to get the matching version.",
                RELOAD,
            ),
        }
    }
}

/// One card in the middle of an otherwise empty window, under the logo.
pub fn lone_card(card: Div, cx: &App) -> Div {
    div()
        .flex()
        .size_full()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .child(
            div()
                .w_full()
                .max_w(CARD_WIDTH)
                .child(logo(true, cx).justify_center().mb(px(32.0)))
                .child(card.p(px(24.0))),
        )
}

pub fn lone_title(title: &'static str) -> Div {
    spaced(title, TIGHT)
        .type_title()
        .font_weight(FontWeight::SEMIBOLD)
}

/// First load failed: say why instead of showing a skeleton for ever, and offer the fix.
pub fn connection_problem(problem: Problem, app: &Entity<AppState>, cx: &App) -> Div {
    let colors = colors(cx);
    let (title, body, button) = problem.copy();
    let app = app.clone();
    let fix = move |_: &gpui::ClickEvent, _: &mut gpui::Window, cx: &mut App| match problem {
        Problem::Disconnected => app.update(cx, AppState::retry_connection),
        Problem::Incompatible => host(cx).reload(),
    };
    let card = card(cx)
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(icon(icons::UNPLUG, ICON_SIZE, colors.destructive))
                .child(lone_title(title)),
        )
        .child(
            paragraph(body, None)
                .mt(px(6.0))
                .text_color(colors.muted_foreground),
        )
        .child(
            primary_button("fix-connection", button, cx)
                .mt(px(20.0))
                .w_full()
                .child(icon(icons::REFRESH, ICON_SIZE, colors.primary_foreground))
                .child(text(button))
                .on_click(fix),
        );
    lone_card(card, cx)
}

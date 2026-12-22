use super::button::small_button;
use super::icon::{busy_icon, icon};
use super::text::{paragraph, text};
use crate::assets::icons;
use crate::platform::local_timestamp;
use crate::theme::{TypeScale, colors};
use gpui::{App, ClickEvent, Div, Role, SharedString, Stateful, Window, div, prelude::*, px};
use oi_core::cases::types::{HistorySyncState, HistorySyncStatus};
use oi_core::copy::cases::{
    EVENTS_FOUND, FIRST_SYNC_HINT, LAST_SYNC, PARTIAL, SYNC, SYNC_PROGRESS, SYNC_STARTED, SYNCING,
};

const ICON_SIZE: f32 = 12.0;
/// The button keeps the focus while a sync runs, so it dims instead of being disabled.
const BUSY_OPACITY: f32 = 0.6;

#[derive(Debug, PartialEq, Eq)]
enum Line {
    Status(String),
    Error(String),
}

/// What there is to say about the sync. `format_time` writes a moment in the user's zone.
fn lines(sync: &HistorySyncStatus, format_time: impl Fn(i64) -> String) -> Vec<Line> {
    if sync.state == HistorySyncState::Running {
        let (pages, events) = (sync.pages, sync.events);
        let progress = format!("{SYNCING}… {pages} {SYNC_PROGRESS} · {events} {EVENTS_FOUND}");
        return vec![Line::Status(progress)];
    }
    let mut lines = Vec::new();
    match (sync.state, sync.last_sync_at) {
        (HistorySyncState::Error, _) => {
            lines.push(Line::Error(sync.message.clone().unwrap_or_default()));
        }
        (_, Some(at)) => lines.push(Line::Status(format!("{LAST_SYNC} {}", format_time(at)))),
        (_, None) => {}
    }
    if sync.last_sync_at.is_none() {
        lines.push(Line::Status(FIRST_SYNC_HINT.to_owned()));
    } else if !sync.complete {
        lines.push(Line::Status(PARTIAL.to_owned()));
    }
    lines
}

fn error_line(index: usize, words: SharedString, cx: &App) -> Stateful<Div> {
    div()
        .id(("sync-error", index))
        .role(Role::Alert)
        .aria_label(words.clone())
        .text_color(colors(cx).destructive)
        .child(paragraph(words, None))
}

/// How reading the account's history goes, and the button that starts it. `request_error` says why
/// the server did not even begin.
pub fn sync_banner(
    sync: &HistorySyncStatus,
    is_requested: bool,
    request_error: Option<SharedString>,
    on_sync: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    cx: &App,
) -> Div {
    let colors = colors(cx);
    let is_busy = is_requested || sync.state == HistorySyncState::Running;
    let mut words = lines(sync, |at| local_timestamp(at, cx));
    // The server's own error comes first, then the request's, then the hints.
    let place = usize::from(matches!(words.first(), Some(Line::Error(_))));
    words.splice(
        place..place,
        request_error.map(|error| Line::Error(error.into())),
    );
    let words = words
        .into_iter()
        .enumerate()
        .map(|(index, line)| match line {
            Line::Status(words) => paragraph(words, None).into_any_element(),
            Line::Error(words) => error_line(index, words.into(), cx).into_any_element(),
        });
    let label = if is_busy { SYNCING } else { SYNC };
    let arrow = icon(icons::REFRESH, ICON_SIZE, colors.foreground);
    let button = small_button("sync", label, false, cx)
        .child(busy_icon(arrow, is_busy))
        .child(text(label));
    let button = button.on_click(on_sync);
    let button = if is_busy {
        button.opacity(BUSY_OPACITY)
    } else {
        button
    };
    let announcement = is_busy.then(|| {
        div()
            .id("sync-status")
            .role(Role::Status)
            .aria_label(SYNC_STARTED)
            .absolute()
    });
    div()
        .relative()
        .flex()
        .flex_none()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .border_y_1()
        .border_color(colors.border_strong)
        .py(px(12.0))
        .child(
            div()
                .min_w(px(0.0))
                .type_xs()
                .tabular()
                .text_color(colors.muted_foreground)
                .children(words),
        )
        .children(announcement)
        .child(button)
}

#[cfg(test)]
mod tests {
    use super::{Line, lines};
    use oi_core::cases::types::{HistorySyncState, HistorySyncStatus};

    const IDLE: HistorySyncStatus = HistorySyncStatus {
        state: HistorySyncState::Idle,
        pages: 0,
        events: 0,
        complete: true,
        message: None,
        last_sync_at: None,
    };
    const HINT: &str = "Pull your inventory history from Steam to see your opening stats. The \
        first sync reads one page every few seconds, so a long history takes a while.";
    const PARTIAL: &str = "History is incomplete — sync to load older pages.";

    fn status(words: &str) -> Line {
        Line::Status(words.to_owned())
    }

    fn said(sync: &HistorySyncStatus) -> Vec<Line> {
        lines(sync, |at| format!("at {at}"))
    }

    #[test]
    fn a_running_sync_says_how_far_it_is_and_nothing_else() {
        let sync = HistorySyncStatus {
            state: HistorySyncState::Running,
            pages: 3,
            events: 12,
            complete: false,
            last_sync_at: Some(5),
            ..IDLE
        };
        assert_eq!(
            said(&sync),
            [status("Syncing… 3 pages read · 12 new events")]
        );
    }

    #[test]
    fn before_the_first_sync_it_says_what_one_does() {
        assert_eq!(said(&IDLE), [status(HINT)]);
        let unfinished = HistorySyncStatus {
            complete: false,
            ..IDLE
        };
        assert_eq!(said(&unfinished), [status(HINT)]);
    }

    #[test]
    fn afterwards_it_says_when_and_whether_all_of_it_is_there() {
        let sync = HistorySyncStatus {
            last_sync_at: Some(5),
            ..IDLE
        };
        assert_eq!(said(&sync), [status("Last synced at 5")]);
        let unfinished = HistorySyncStatus {
            complete: false,
            ..sync
        };
        assert_eq!(
            said(&unfinished),
            [status("Last synced at 5"), status(PARTIAL)]
        );
    }

    #[test]
    fn a_failed_sync_says_why_in_place_of_when() {
        let failed = HistorySyncStatus {
            state: HistorySyncState::Error,
            message: Some("Steam said no".to_owned()),
            last_sync_at: Some(5),
            ..IDLE
        };
        let error = || Line::Error("Steam said no".to_owned());
        assert_eq!(said(&failed), [error()]);
        let first = HistorySyncStatus {
            last_sync_at: None,
            ..failed
        };
        assert_eq!(said(&first), [error(), status(HINT)]);
    }
}

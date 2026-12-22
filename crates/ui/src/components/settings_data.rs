use super::account_actions::account_problem;
use super::button::{button, destructive_outline_button};
use super::dialog::{Confirmation, confirm_danger};
use super::icon::{busy_icon, icon};
use super::settings_section::{SectionExtras, settings_row, settings_rows, settings_section};
use super::text::{paragraph, text};
use crate::assets::icons;
use crate::state::{AppState, RefreshAccounts};
use crate::theme::{TypeScale, colors};
use gpui::{
    AnyElement, App, Context, Div, Entity, IntoElement, Render, Stateful, Subscription, Task,
    Window, div, prelude::*, px,
};
use oi_core::copy::{common, refresh, settings::data as copy};

const ICON_SIZE: f32 = 14.0;
/// The React app speaks of the browser here, and this one has none.
const RESET_WARNING: &str = "This restores the defaults for this app.";

/// Settings > Data: reads everything from the server again, and puts the settings back.
pub struct SettingsData {
    app: Entity<AppState>,
    refresh: Entity<RefreshAccounts>,
    _watches: [Subscription; 2],
}

impl SettingsData {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let refresh = cx.new(|_| RefreshAccounts::new(app.clone()));
        Self {
            _watches: [
                cx.observe(&app, |_, _, cx| cx.notify()),
                cx.observe(&refresh, |_, _, cx| cx.notify()),
            ],
            app,
            refresh,
        }
    }

    fn refresh_row(&self, cx: &App) -> Div {
        let (app, refresh) = (self.app.read(cx), self.refresh.read(cx));
        let colors = colors(cx);
        let line = |words: String| {
            let line = paragraph(words, None).mt(px(4.0)).type_xs();
            line.text_color(colors.muted_foreground).into_any_element()
        };
        let skipped = app.skipped_by_refresh();
        let details: Vec<AnyElement> = [
            Some(line(refresh::scope(app.refresh_scope()))),
            (skipped > 0).then(|| line(refresh::skipped(skipped))),
            refresh.error().map(|error| {
                let problem = account_problem("refresh-failed", error, cx);
                problem.mt(px(4.0)).into_any_element()
            }),
        ]
        .into_iter()
        .flatten()
        .collect();
        let busy = refresh.is_busy();
        let disabled = busy || !app.has_ready_account();
        let label = if busy {
            common::REFRESHING
        } else {
            copy::REFRESH_DATA
        };
        let arrows = icon(icons::REFRESH, ICON_SIZE, colors.foreground);
        let entity = self.refresh.clone();
        let control = button("refresh", label, disabled, cx)
            .child(busy_icon(arrows, busy))
            .child(text(label))
            .when(!disabled, |button| {
                button.on_click(move |_, _, cx| entity.update(cx, RefreshAccounts::refresh))
            });
        settings_row(
            copy::REFRESH_TITLE,
            copy::REFRESH_BODY,
            details,
            control,
            cx,
        )
    }

    fn reset_button(&self, cx: &App) -> Stateful<Div> {
        let app = self.app.clone();
        destructive_outline_button("reset", copy::RESET_BUTTON, cx)
            .child(text(copy::RESET_BUTTON))
            .on_click(move |_, window, cx| {
                let app = app.clone();
                confirm_danger(reset_words(), window, cx, move |_, cx| {
                    app.update(cx, AppState::reset_settings);
                    Task::ready(Ok(()))
                });
            })
    }
}

fn reset_words() -> Confirmation {
    Confirmation {
        title: copy::RESET_DIALOG_TITLE.into(),
        warning: RESET_WARNING.into(),
        effects: copy::RESET_EFFECTS.map(Into::into).to_vec(),
        acknowledgement: copy::RESET_CHECKBOX.into(),
        confirm: copy::RESET_CONFIRM.into(),
        working: copy::RESET_WORKING.into(),
        cancel: copy::RESET_CANCEL.into(),
    }
}

impl Render for SettingsData {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let reset = settings_row(copy::RESET, copy::RESET_BODY, [], self.reset_button(cx), cx);
        let section = |title, row: Div| {
            let rows = settings_rows([row], cx);
            settings_section(title, SectionExtras::default(), rows, cx)
        };
        div()
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(section(copy::TITLE, self.refresh_row(cx)))
            .child(section(copy::RESET_TITLE, reset))
    }
}

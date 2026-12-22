use super::config::{
    BLINK_MS, BLINK_OPACITY, CANCEL, CANCEL_FAILED, CANCELLED, CANCELLING, DISMISS, ICON_SIZE,
    LIVE_DOT, MOST_FAILURES, PROGRESS_LABEL, REGION_LABEL, SEPARATOR, TRACK_HEIGHT, finished,
    more_failures, plan_finished, plan_step, running,
};
use super::conveyor::{conveyor, phase};
use crate::assets::icons;
use crate::components::button::small_button;
use crate::components::icon::icon;
use crate::components::panel::card;
use crate::components::text::{paragraph, text};
use crate::platform::host;
use crate::state::{AppState, post};
use crate::theme::{Theme, TypeScale, colors};
use crate::viewport::Viewport;
use gpui::{
    AnyElement, App, BoxShadow, Context, Div, Entity, IntoElement, Render, Role, SharedString,
    Stateful, Subscription, Window, div, point, prelude::*, px, relative,
};
use oi_core::accounts::account_names::account_name;
use oi_core::storage::config::storage_api;
use oi_core::storage::types::{AccountState, PlanProgress, TransferFailure, TransferState};
use std::collections::HashMap;

/// What became of a press on Cancel, while the move still runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Cancel {
    Asked,
    Failed,
}

/// A banner for each account that moves items or just did. They are under the page and not above
/// its title, so one that appears never pushes the page down.
///
/// The place is there without banners too: it announces them, and it takes the focus when what
/// started a move goes away.
pub struct TransferStatus {
    app: Entity<AppState>,
    /// By account. Gone once the move is, so that the next one starts afresh.
    cancels: HashMap<String, Cancel>,
    _watch: Subscription,
}

/// A finished move.
struct Outcome<'a> {
    total: u32,
    done: u32,
    to: &'a str,
    cancelled: bool,
    failures: &'a [TransferFailure],
    plan: Option<&'a PlanProgress>,
}

impl TransferStatus {
    pub fn new(app: Entity<AppState>, cx: &mut Context<Self>) -> Self {
        let watch = cx.observe(&app, |this, app, cx| {
            let accounts = app.read(cx).accounts();
            this.cancels.retain(|id, _| {
                let mut accounts = accounts.iter();
                accounts.any(|account| account.account.steam_id == *id && is_running(account))
            });
            cx.notify();
        });
        Self {
            app,
            cancels: HashMap::new(),
            _watch: watch,
        }
    }

    fn cancel(&mut self, account_id: &str, cx: &mut Context<Self>) {
        if self.cancels.get(account_id) == Some(&Cancel::Asked) {
            return;
        }
        let id = account_id.to_owned();
        self.cancels.insert(id.clone(), Cancel::Asked);
        let answer = post(storage_api::TRANSFER_CANCEL.to_owned(), account_id, cx);
        cx.spawn(async move |this, cx| {
            if answer.await.is_ok() {
                return;
            }
            // The app may be gone by now, and so may the move.
            let _ = this.update(cx, |this, cx| {
                if let Some(cancel) = this.cancels.get_mut(&id) {
                    *cancel = Cancel::Failed;
                    cx.notify();
                }
            });
        })
        .detach();
        cx.notify();
    }

    fn banner(
        &self,
        account: &AccountState,
        is_named: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Stateful<Div>> {
        let id = &account.account.steam_id;
        let content: Vec<AnyElement> = match &account.snapshot.transfer {
            TransferState::Idle => return None,
            TransferState::Running {
                total,
                done,
                from_name,
                to_name,
                plan,
            } => {
                let words = running(*done, *total, from_name, to_name);
                let conveyor = conveyor(
                    (from_name, to_name),
                    (total.saturating_sub(*done), *done),
                    window,
                    cx,
                );
                let failed = self.cancels.get(id) == Some(&Cancel::Failed);
                let failed = failed.then(|| {
                    let words = paragraph(CANCEL_FAILED, None);
                    words.text_color(colors(cx).destructive).into_any_element()
                });
                std::iter::once(self.running(id, words, plan.as_ref(), window, cx))
                    .chain(failed)
                    .chain([
                        conveyor.into_any_element(),
                        progress(*done, *total, true, cx).into_any_element(),
                    ])
                    .collect()
            }
            TransferState::Finished {
                total,
                done,
                to_name,
                cancelled,
                failures,
                plan,
                ..
            } => {
                let outcome = Outcome {
                    total: *total,
                    done: *done,
                    to: to_name,
                    cancelled: *cancelled,
                    failures,
                    plan: plan.as_ref(),
                };
                let progress = progress(*done, *total, false, cx).into_any_element();
                [outcome.line(id, cx).into_any_element(), progress]
                    .into_iter()
                    .chain(outcome.failures(cx).map(IntoElement::into_any_element))
                    .collect()
            }
        };
        let margin = Viewport::of(window).page_padding();
        let owner = is_named.then(|| {
            text(account_name(account).to_owned())
                .type_xs()
                .text_color(colors(cx).muted_foreground)
        });
        Some(
            card(cx)
                .id(SharedString::from(id.clone()))
                .border_color(colors(cx).border_strong)
                .mx(margin)
                .mb(margin)
                .flex()
                .flex_col()
                .gap(px(12.0))
                .px(px(16.0))
                .py(px(12.0))
                .children(owner)
                .children(content),
        )
    }

    fn running(
        &self,
        account_id: &str,
        words: String,
        plan: Option<&PlanProgress>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let step = plan.map(|plan| format!("{SEPARATOR}{}", plan_step(plan.step, plan.steps)));
        let words = format!("{words}{}", step.unwrap_or_default());
        let is_asked = self.cancels.get(account_id) == Some(&Cancel::Asked);
        let label = if is_asked { CANCELLING } else { CANCEL };
        let id = account_id.to_owned();
        let cancel = small_button("cancel", label, is_asked, cx)
            .child(text(label))
            .when(!is_asked, |button| {
                button.on_click(cx.listener(move |this, _, _, cx| this.cancel(&id, cx)))
            });
        let words = paragraph(words, None).tabular().min_w(px(0.0));
        row(words_row().child(live_dot(window, cx)).child(words), cancel).into_any_element()
    }
}

fn is_running(account: &AccountState) -> bool {
    matches!(account.snapshot.transfer, TransferState::Running { .. })
}

/// The accent's one status. It blinks in two steps.
fn live_dot(window: &mut Window, cx: &App) -> Div {
    let colors = colors(cx);
    let is_faint = !cx.reduce_motion() && {
        window.request_animation_frame();
        (0.25..0.75).contains(&phase(host(cx).now_ms(), BLINK_MS))
    };
    div()
        .flex_none()
        .size(LIVE_DOT)
        .rounded_full()
        .border_1()
        .border_color(colors.accent_edge)
        .bg(colors.accent)
        .when(is_faint, |dot| dot.opacity(BLINK_OPACITY))
}

/// Words too long to stand beside the mark go below it.
fn words_row() -> Div {
    let row = div().flex().flex_wrap().min_w(px(0.0));
    row.items_center().gap_x(px(8.0))
}

/// What happens, with the button that acts on it at the end.
fn row(words: Div, button: Stateful<Div>) -> Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(words)
        .child(button)
}

#[expect(clippy::cast_possible_truncation, reason = "a part of the bar")]
fn progress(done: u32, total: u32, is_live: bool, cx: &App) -> Stateful<Div> {
    let theme = cx.global::<Theme>();
    let colors = theme.colors;
    let share = f64::from(done) / f64::from(total.max(1));
    // Lime while it runs, grey once it is over.
    let bar = div().h_full().w(relative(share.min(1.0) as f32));
    let bar = if is_live {
        bar.border_r_1()
            .border_color(colors.accent_edge)
            .bg(colors.accent)
    } else {
        bar.bg(theme.wear_fills()[1])
    };
    div()
        .id("progress")
        .role(Role::ProgressIndicator)
        .aria_label(PROGRESS_LABEL)
        .aria_min_numeric_value(0.0)
        .aria_max_numeric_value(f64::from(total))
        .aria_numeric_value(f64::from(done))
        .h(TRACK_HEIGHT)
        .overflow_hidden()
        .rounded_sm()
        .border_1()
        .border_color(colors.control)
        .child(bar)
}

impl Outcome<'_> {
    fn line(&self, account_id: &str, cx: &App) -> Div {
        let colors = colors(cx);
        let words = match self.plan {
            Some(plan) => plan_finished(self.done, self.total, plan.steps),
            None => finished(self.done, self.total, self.to),
        };
        let cancelled = self.cancelled.then(|| format!("{SEPARATOR}{CANCELLED}"));
        let words = format!("{words}{}", cancelled.unwrap_or_default());
        let (drawing, color) = if self.failures.is_empty() {
            (icons::CHECK, colors.success)
        } else {
            (icons::CIRCLE_X, colors.destructive)
        };
        let id = account_id.to_owned();
        let dismiss = small_button("dismiss", DISMISS, false, cx)
            .child(text(DISMISS))
            .on_click(move |_, _, cx| {
                let answer = post(storage_api::TRANSFER_DISMISS.to_owned(), &id, cx);
                cx.spawn(async move |_| {
                    if let Err(error) = answer.await {
                        tracing::warn!(%error, "a finished move was not dismissed");
                    }
                })
                .detach();
            });
        let words = paragraph(words, None).tabular().min_w(px(0.0));
        let words = words_row()
            .text_color(color)
            .child(icon(drawing, ICON_SIZE, color))
            .child(words);
        row(words, dismiss)
    }

    fn failures(&self, cx: &App) -> Option<Div> {
        let shown = self.failures.iter().take(MOST_FAILURES);
        let shown = shown.map(|failure| format!("{}: {}", failure.name, failure.reason));
        let hidden = self.failures.len().saturating_sub(MOST_FAILURES);
        let more = (hidden > 0).then(|| more_failures(hidden));
        (!self.failures.is_empty()).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .type_xs()
                .text_color(colors(cx).destructive)
                .children(shown.chain(more).map(|words| paragraph(words, None)))
        })
    }
}

impl Render for TransferStatus {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focus = self.app.read(cx).transfer_status_focus().clone();
        let accounts = self.app.read(cx).accounts().to_vec();
        let is_named = accounts.len() > 1;
        let banners: Vec<_> = accounts
            .iter()
            .filter_map(|account| self.banner(account, is_named, window, cx))
            .collect();
        let ring = BoxShadow {
            color: colors(cx).accent_ink,
            offset: point(px(0.0), px(0.0)),
            blur_radius: px(0.0),
            spread_radius: px(2.0),
            inset: true,
        };
        div()
            .id("transfer-status")
            .role(Role::Status)
            .aria_label(REGION_LABEL)
            .track_focus(&focus)
            .flex_none()
            .focus_visible(|style| style.shadow(vec![ring]))
            .children(banners)
    }
}

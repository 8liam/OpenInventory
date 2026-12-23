//! The button that runs the plan, and the question before it does.

use super::config::{BLOCKED_OPACITY, ITEMS_UNAVAILABLE, RUN, blocker, dialog, title_for, warning};
use super::note;
use super::panel::OrganiserPanel;
use crate::components::button::primary_button;
use crate::components::dialog::{Confirmation, confirm_danger};
use crate::components::text::text;
use crate::state::post_json;
use gpui::{Context, Div, Window, div, prelude::*, px};
use oi_core::organiser::types::{MovePlan, PlanRequest, PlanRequestStep};
use oi_core::storage::config::storage_api;
use oi_core::storage::types::AccountScoped;
use serde::Serialize;

/// What the server is asked to run.
#[derive(Serialize)]
struct RunPlan {
    #[serde(flatten)]
    account: AccountScoped,
    #[serde(flatten)]
    plan: PlanRequest,
}

fn request(account_id: &str, plan: &MovePlan) -> RunPlan {
    let steps = plan.steps.iter().map(|step| PlanRequestStep {
        from: step.from.clone(),
        to: step.to.clone(),
        item_ids: step.item_ids.clone(),
    });
    RunPlan {
        account: AccountScoped {
            account_id: account_id.to_owned(),
        },
        plan: PlanRequest {
            steps: steps.collect(),
        },
    }
}

impl OrganiserPanel {
    /// Why the plan cannot run now.
    fn blocker(&self) -> Option<&'static str> {
        if self.now.busy {
            Some(blocker::BUSY)
        } else if self.now.inventory.is_none() {
            Some(ITEMS_UNAVAILABLE)
        } else if self.rules.is_empty() {
            Some(blocker::NEEDS_RULES)
        } else if self.plan.blocked {
            Some(blocker::PROBLEMS)
        } else if self.plan.executable {
            None
        } else if self.plan.rule_reports.iter().all(|rule| rule.matched == 0) {
            Some(blocker::NO_MATCHES)
        } else {
            Some(blocker::NOTHING_TO_MOVE)
        }
    }

    /// The plan is the one on screen now. What changes behind the dialog does not change what the
    /// user agreed to; the server checks every step again.
    fn ask(&self, window: &mut Window, cx: &mut Context<Self>) {
        let now = &self.now;
        let title = now.account_name.as_ref();
        let title = title.map_or_else(|| dialog::TITLE.into(), |name| title_for(name).into());
        let words = Confirmation {
            title,
            warning: warning(self.plan.items_to_move, self.plan.steps.len()).into(),
            effects: dialog::EFFECTS.map(Into::into).to_vec(),
            acknowledgement: dialog::ACKNOWLEDGEMENT.into(),
            confirm: dialog::CONFIRM.into(),
            working: dialog::WORKING.into(),
            cancel: dialog::CANCEL.into(),
        };
        let request = request(&now.account_id, &self.plan);
        confirm_danger(words, window, cx, move |_, cx| {
            let answer = post_json(storage_api::TRANSFER_PLAN.to_owned(), &request, cx);
            cx.foreground_executor().spawn(async move {
                let answer = answer.await;
                answer.map_err(|error| error.to_string().into())
            })
        });
    }

    pub(super) fn run_row(&self, cx: &mut Context<Self>) -> Div {
        let blocker = self.blocker();
        // Blocked, and still in the tab order: a run makes the account busy, and a button that is
        // disabled could not take the focus back from the dialog.
        let run = primary_button("run", RUN, false, cx)
            .flex_none()
            .track_focus(&self.run_button)
            .child(text(RUN));
        let run = match blocker {
            Some(words) => run
                .aria_description(words)
                .opacity(BLOCKED_OPACITY)
                .cursor_default(),
            None => run.on_click(cx.listener(|this, _, window, cx| this.ask(window, cx))),
        };
        div()
            .flex()
            .flex_none()
            .flex_wrap()
            .items_center()
            .gap(px(12.0))
            .child(run)
            .children(blocker.map(|words| note(words, cx)))
    }
}

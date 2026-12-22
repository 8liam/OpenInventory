use super::config::{
    BUSY, DESCRIPTION, ITEMS_UNAVAILABLE, MUTED_CLASS, NEEDS_RULES, NO_MATCHES, NOTE_CLASS,
    NOTHING_TO_MOVE, ROOT_CLASS, RUN, RUN_BLOCKED, RUN_BLOCKED_CLASS, RUN_ROW_CLASS, TITLE, dialog,
};
use super::rules::RuleList;
use crate::client::post_json;
use crate::components::button::{Button, ButtonVariant};
use crate::components::danger_dialog::DangerDialog;
use crate::components::organiser_rule_form::{OrganiserRuleForm, Suggestions};
use crate::components::plan_preview::PlanPreview;
use crate::dom::{after_render, aria, restore_lost_focus, use_id};
use crate::stores::use_organiser_rules;
use crate::view::shown;
use leptos::html;
use leptos::prelude::*;
use oi_core::items::listed_item::ListedItem;
use oi_core::items::types::ItemView;
use oi_core::organiser::plan::compute_plan;
use oi_core::organiser::types::{
    MovePlan, PlanInput, PlanRequest, PlanRequestStep, PlanStep, PlannerItem,
};
use oi_core::storage::config::storage_api::TRANSFER_PLAN;
use oi_core::storage::types::{AccountScoped, StorageUnit};
use serde::Serialize;
use std::collections::HashSet;
use std::sync::Arc;

/// The body of a request to run a plan.
#[derive(Serialize)]
struct RunPlan {
    #[serde(flatten)]
    account: AccountScoped,
    #[serde(flatten)]
    plan: PlanRequest,
}

fn request_step(step: &PlanStep) -> PlanRequestStep {
    PlanRequestStep {
        from: step.from.clone(),
        to: step.to.clone(),
        item_ids: step.item_ids.clone(),
    }
}

/// Rules for where items belong, a preview of the moves they ask for, and the button that runs
/// them after a confirmation.
#[component]
pub fn OrganiserPanel(
    /// Every item across the inventory and loaded units.
    #[prop(into)]
    items: Signal<Vec<Arc<ListedItem>>>,
    /// False while the item list is loading or failed, so an empty list is not read as "nothing to
    /// move".
    #[prop(into)]
    items_ready: Signal<bool>,
    #[prop(into)] units: Signal<Vec<StorageUnit>>,
    /// The account the plan acts on; none in the all-accounts view, where nothing can run.
    #[prop(into)]
    account_id: Signal<Option<String>>,
    /// Names the account in the run confirmation; left out when only one account is tracked.
    #[prop(optional, into)]
    account_name: MaybeProp<String>,
    /// A transfer is already running, so nothing can start.
    #[prop(into)]
    busy: Signal<bool>,
) -> impl IntoView {
    let unit_ids = Memo::new(move |_| {
        let units = units.read();
        units
            .iter()
            .map(|unit| unit.id.clone())
            .collect::<HashSet<_>>()
    });
    let rules = use_organiser_rules(account_id, unit_ids.into());
    let plan = Memo::new(move |_| {
        let items = items.read();
        let items = items.iter().map(|item| -> &ItemView { item });
        let items: Vec<PlannerItem<'_>> = items.map(PlannerItem::from).collect();
        compute_plan(&PlanInput {
            items: &items,
            units: &units.read(),
            rules: &rules.rules.read(),
        })
    });
    let suggestions = Memo::new(move |_| Suggestions::from_items(&items.read()));
    let items_ready = Memo::new(move |_| items_ready.get());

    // The plan frozen when the dialog opened, so what is confirmed is what was reviewed.
    let reviewing = RwSignal::new(None::<MovePlan>);
    let run_button = NodeRef::<html::Button>::new();
    let blocker_id = use_id();
    let blocker = Memo::new(move |_| {
        let plan = plan.read();
        if busy.get() {
            Some(BUSY)
        } else if !items_ready.get() {
            Some(ITEMS_UNAVAILABLE)
        } else if rules.rules.read().is_empty() {
            Some(NEEDS_RULES)
        } else if plan.blocked {
            Some(RUN_BLOCKED)
        } else if plan.executable {
            None
        } else if plan.rule_reports.iter().all(|report| report.matched == 0) {
            Some(NO_MATCHES)
        } else {
            Some(NOTHING_TO_MOVE)
        }
    });
    let blocked = Memo::new(move |_| blocker.get().is_some());

    let review = move |_| {
        if !blocked.get_untracked() {
            reviewing.set(Some(plan.get_untracked()));
        }
    };
    let run = move || {
        let steps = reviewing.with_untracked(|plan| {
            let plan = plan.as_ref()?;
            Some(plan.steps.iter().map(request_step).collect())
        });
        let request = account_id
            .get_untracked()
            .zip(steps)
            .map(|(account_id, steps)| RunPlan {
                account: AccountScoped { account_id },
                plan: PlanRequest { steps },
            });
        async move {
            let Some(request) = request else {
                return Ok(());
            };
            Ok(post_json(TRANSFER_PLAN, &request).await?)
        }
    };
    let close = move |()| {
        reviewing.set(None);
        // The dialog hands focus back to the button that opened it; if that did not happen, do it
        // here.
        after_render(move || {
            let button = run_button.try_get_untracked().flatten();
            restore_lost_focus(button.as_deref().map(AsRef::as_ref), None);
        });
    };
    let warning = move || {
        reviewing.with(|plan| {
            let plan = plan.as_ref();
            plan.map_or_else(String::new, |plan| {
                dialog::warning(plan.items_to_move, plan.steps.len())
            })
        })
    };
    let preview = move || {
        if items_ready.get() {
            view! { <PlanPreview plan=plan rules=rules.rules /> }.into_any()
        } else {
            view! { <p class=MUTED_CLASS>{ITEMS_UNAVAILABLE}</p> }.into_any()
        }
    };
    let reason = move || {
        blocker.get().map(|blocker| {
            view! {
                <span id=blocker_id class=NOTE_CLASS>
                    {blocker}
                </span>
            }
        })
    };
    view! {
        <div class=ROOT_CLASS aria-label=TITLE>
            <p class=MUTED_CLASS>{DESCRIPTION}</p>
            <RuleList rules=rules units=units />
            <OrganiserRuleForm
                units=units
                suggestions=suggestions
                on_add=move |rule| rules.add(rule)
            />
            {preview}
            <div class=RUN_ROW_CLASS>
                // aria-disabled, not disabled: once a run starts the button is "busy", and a
                // disabled opener could not take focus back when the dialog closes.
                <Button
                    node_ref=run_button
                    variant=ButtonVariant::Primary
                    attr:aria-disabled=move || aria(blocked.get())
                    attr:aria-describedby=move || blocked.get().then(|| blocker_id.to_string())
                    class=move || if blocked.get() { RUN_BLOCKED_CLASS } else { "" }
                    on:click=review
                >
                    {RUN}
                </Button>
                {reason}
            </div>
            <DangerDialog
                open=Signal::derive(move || reviewing.read().is_some())
                title=Signal::derive(move || dialog::title(shown(account_name).as_deref()))
                warning=Signal::derive(warning)
                effects=dialog::EFFECTS.map(str::to_owned).to_vec()
                acknowledgement=dialog::ACKNOWLEDGEMENT
                confirm_label=dialog::CONFIRM
                working_label=dialog::WORKING
                cancel_label=dialog::CANCEL
                on_confirm=run
                on_close=close
            />
        </div>
    }
}

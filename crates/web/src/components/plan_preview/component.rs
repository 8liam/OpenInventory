use super::config::{
    HEADING, HEADING_CLASS, INVENTORY_NOTE, LINE_LIST_CLASS, MUTED_CLASS, NO_CHANGES, NO_MATCHES,
    NO_RULES, NOTE_CLASS, NOTHING_TO_MOVE, PROBLEM_LIST_CLASS, PROBLEMS_CLASS, PROBLEMS_HEADING,
    ROOT_CLASS, RULES_HEADING, STEP_LIST_CLASS, STEPS_HEADING, SUBHEADING_CLASS, TABULAR_CLASS,
    UNITS_HEADING, VIA_INVENTORY, problem, rule_line, severity_class, step, summary, unit_line,
};
use leptos::prelude::*;
use oi_core::organiser::types::{MovePlan, OrganiserRule, PlanProblem, PlanStep, UnitChange};
use oi_core::storage::config::storage_limits::UNIT_CAPACITY;

/// The item count, the steps and the units they change.
fn moves(plan: &MovePlan) -> impl IntoView + use<> {
    let step = |move_: &PlanStep| {
        let PlanStep {
            item_ids,
            from_name,
            to_name,
            via_inventory,
            ..
        } = move_;
        let text = step(item_ids.len(), from_name, to_name);
        view! { <li class=TABULAR_CLASS>{text} {via_inventory.then_some(VIA_INVENTORY)}</li> }
    };
    let change = |change: &UnitChange| {
        let line = unit_line(&change.name, change.before, change.after, UNIT_CAPACITY);
        view! { <li class=TABULAR_CLASS>{line}</li> }
    };
    let via_inventory = plan.steps.iter().any(|step| step.via_inventory);
    view! {
        <p class=TABULAR_CLASS>{summary(plan.items_to_move, plan.steps.len(), plan.gc_actions)}</p>
        {via_inventory.then(|| view! { <p class=NOTE_CLASS>{INVENTORY_NOTE}</p> })}
        <div>
            <h3 class=SUBHEADING_CLASS>{STEPS_HEADING}</h3>
            <ol class=STEP_LIST_CLASS>{plan.steps.iter().map(step).collect_view()}</ol>
        </div>
        <div>
            <h3 class=SUBHEADING_CLASS>{UNITS_HEADING}</h3>
            <ul class=LINE_LIST_CLASS>{plan.unit_changes.iter().map(change).collect_view()}</ul>
        </div>
    }
}

/// What a plan would do, without doing it.
#[component]
pub fn PlanPreview(
    #[prop(into)] plan: Signal<MovePlan>,
    #[prop(into)] rules: Signal<Vec<OrganiserRule>>,
) -> impl IntoView {
    let no_rules = Memo::new(move |_| rules.read().is_empty());
    let problems = Memo::new(move |_| {
        let rules = rules.read();
        let place = |id: &str| rules.iter().position(|rule| rule.id == id);
        let describe = |found: &PlanProblem| {
            let text = problem(found, |id| place(id).map_or(0, |index| index + 1));
            (severity_class(found.severity()), text)
        };
        plan.read()
            .problems
            .iter()
            .map(describe)
            .collect::<Vec<_>>()
    });
    let has_problems = Memo::new(move |_| !problems.read().is_empty());
    // The alert stays while there are problems, so a changed one is announced and no other.
    let problems = move || {
        has_problems.get().then(|| {
            let lines = move || {
                let problems = problems.get().into_iter();
                problems
                    .map(|(class, text)| view! { <li class=class>{text}</li> })
                    .collect_view()
            };
            view! {
                <div class=PROBLEMS_CLASS role="alert">
                    <h3 class=SUBHEADING_CLASS>{PROBLEMS_HEADING}</h3>
                    <ul class=PROBLEM_LIST_CLASS>{lines}</ul>
                </div>
            }
        })
    };
    let moves = move || {
        let plan = plan.read();
        if plan.items_to_move > 0 {
            return moves(&plan).into_any();
        }
        let no_matches = plan.rule_reports.iter().all(|report| report.matched == 0);
        let reason = if no_matches {
            NO_MATCHES
        } else {
            NOTHING_TO_MOVE
        };
        view! { <p class=MUTED_CLASS>{reason}</p> }.into_any()
    };
    let reports = move || {
        let plan = plan.read();
        let reports = plan.rule_reports.iter().enumerate();
        let line = |(index, report)| {
            view! { <li class=TABULAR_CLASS>{rule_line(index + 1, report)}</li> }
        };
        reports.map(line).collect_view()
    };
    let body = move || {
        if no_rules.get() {
            return view! { <p class=MUTED_CLASS>{NO_RULES}</p> }.into_any();
        }
        view! {
            {problems}
            {moves}
            <div>
                <h3 class=SUBHEADING_CLASS>{RULES_HEADING}</h3>
                <ul class=LINE_LIST_CLASS>{reports}</ul>
            </div>
            <p class=NOTE_CLASS>{NO_CHANGES}</p>
        }
        .into_any()
    };
    view! {
        <section class=ROOT_CLASS aria-label=HEADING>
            <h2 class=HEADING_CLASS>{HEADING}</h2>
            {body}
        </section>
    }
}

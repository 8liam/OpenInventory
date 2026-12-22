use super::config::{
    ADD_CONDITION, ADD_RULE, BUTTONS_CLASS, CHOOSE_TARGET, CONDITION_KIND_LABEL, ERROR_CLASS,
    FORM_CLASS, HEADING, HEADING_CLASS, INPUT_CLASS, INVALID, KIND_CLASS, NO_TARGET,
    REMOVE_CONDITION, ROW_CLASS, TARGET_CLASS, TARGET_LABEL, TARGET_LABEL_CLASS, VALUE_LABEL,
    VALUE_PLACEHOLDER, kind_label, list_id,
};
use super::suggestions::Suggestions;
use crate::components::button::{Button, ButtonVariant};
use crate::components::select::{Select, SelectOption};
use crate::dom::{controlled_input, new_random_id};
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::organiser::config::{MAX_CONDITIONS_PER_RULE, MAX_VALUE_LENGTH};
use oi_core::organiser::types::{ConditionKind, OrganiserRule, RuleCondition};
use oi_core::storage::types::StorageUnit;
use oi_core::utils::js_text::js_trim;
use web_sys::SubmitEvent;

type Conditions = RwSignal<Vec<RuleCondition>>;

const fn blank() -> RuleCondition {
    RuleCondition {
        kind: ConditionKind::Category,
        value: String::new(),
    }
}

fn kind_options() -> Vec<SelectOption> {
    let option = |kind: &ConditionKind| SelectOption {
        id: kind.to_string(),
        label: kind_label(*kind).to_owned(),
        ..SelectOption::default()
    };
    ConditionKind::ALL.iter().map(option).collect()
}

fn unit_options(units: &[StorageUnit]) -> Vec<SelectOption> {
    let option = |id: &str, label: &str| SelectOption {
        id: id.to_owned(),
        label: label.to_owned(),
        ..SelectOption::default()
    };
    let units = units.iter().map(|unit| option(&unit.id, &unit.name));
    std::iter::once(option(NO_TARGET, CHOOSE_TARGET))
        .chain(units)
        .collect()
}

/// One condition: what to look at, and the value it must have.
#[component]
fn ConditionRow(
    conditions: Conditions,
    index: usize,
    condition: Signal<RuleCondition>,
) -> impl IntoView {
    let kind = Memo::new(move |_| condition.read().kind);
    let value = Memo::new(move |_| condition.read().value.clone());
    let patch = move |change: &dyn Fn(&mut RuleCondition)| {
        conditions.update(|conditions| {
            if let Some(condition) = conditions.get_mut(index) {
                change(condition);
            }
        });
    };
    let choose_kind = move |id: String| {
        if let Some(kind) = ConditionKind::parse(&id) {
            patch(&|condition| condition.kind = kind);
        }
    };
    let type_value = move |text: String| patch(&|condition| condition.value.clone_from(&text));
    let removable = Memo::new(move |_| conditions.read().len() > 1);
    let remove = move |_| {
        conditions.update(|conditions| {
            conditions.remove(index);
        });
    };
    let remove_button = move || {
        removable.get().then(|| {
            view! {
                <Button small=true on:click=remove>
                    {REMOVE_CONDITION}
                </Button>
            }
        })
    };
    view! {
        <div class=ROW_CLASS>
            <Select
                value=Signal::derive(move || kind.get().to_string())
                aria_label=CONDITION_KIND_LABEL
                class=KIND_CLASS
                options=kind_options()
                on_change=choose_kind
            />
            <input
                aria-label=VALUE_LABEL
                placeholder=VALUE_PLACEHOLDER
                list=move || list_id(kind.get())
                maxlength=MAX_VALUE_LENGTH
                value=value.get_untracked()
                prop:value=value
                on:input=controlled_input(value.into(), Callback::new(type_value))
                class=INPUT_CLASS
            />
            {remove_button}
        </div>
    }
}

/// Builds one rule out of conditions and the unit matching items go to.
#[component]
pub fn OrganiserRuleForm(
    #[prop(into)] units: Signal<Vec<StorageUnit>>,
    #[prop(into)] suggestions: Signal<Suggestions>,
    #[prop(into)] on_add: Callback<OrganiserRule>,
) -> impl IntoView {
    let conditions: Conditions = RwSignal::new(vec![blank()]);
    let target = RwSignal::new(NO_TARGET.to_owned());
    let touched = RwSignal::new(false);
    let complete = Memo::new(move |_| {
        let conditions = conditions.read();
        let mut values = conditions.iter().map(|condition| js_trim(&condition.value));
        values.all(|value| !value.is_empty()) && *target.read() != NO_TARGET
    });
    let full = Memo::new(move |_| conditions.read().len() >= MAX_CONDITIONS_PER_RULE);

    let submit = move |event: SubmitEvent| {
        event.prevent_default();
        touched.set(true);
        if !complete.get_untracked() {
            return;
        }
        let id = match new_random_id() {
            Ok(id) => id,
            Err(error) => {
                leptos::logging::error!("could not make an id for the rule: {error:?}");
                return;
            }
        };
        let trimmed = |condition: &RuleCondition| RuleCondition {
            kind: condition.kind,
            value: js_trim(&condition.value).to_owned(),
        };
        on_add.run(OrganiserRule {
            id,
            target_unit_id: target.get_untracked(),
            conditions: conditions.read_untracked().iter().map(trimmed).collect(),
        });
        conditions.set(vec![blank()]);
        target.set(NO_TARGET.to_owned());
        touched.set(false);
    };

    let rows = keyed(
        Signal::derive(move || conditions.get().into_iter().enumerate().collect()),
        |index, _| index,
        move |row: Signal<(usize, RuleCondition)>| {
            let index = row.read_untracked().0;
            let condition = Signal::derive(move || row.get().1);
            view! { <ConditionRow conditions=conditions index=index condition=condition /> }
        },
    );
    let lists = ConditionKind::ALL.iter().map(|kind| {
        let values = Memo::new(move |_| suggestions.read().of(*kind).to_vec());
        let options = move || {
            let values = values.get().into_iter();
            values
                .map(|value| view! { <option value=value></option> })
                .collect_view()
        };
        view! { <datalist id=list_id(*kind)>{options}</datalist> }
    });
    let hint = move || {
        (touched.get() && !complete.get()).then(|| {
            view! {
                <p role="alert" class=ERROR_CLASS>
                    {INVALID}
                </p>
            }
        })
    };
    view! {
        <form class=FORM_CLASS aria-label=HEADING on:submit=submit>
            <h2 class=HEADING_CLASS>{HEADING}</h2>
            {rows}
            {lists.collect_view()}
            <div class=ROW_CLASS>
                <span class=TARGET_LABEL_CLASS>{TARGET_LABEL}</span>
                <Select
                    value=target
                    aria_label=TARGET_LABEL
                    class=TARGET_CLASS
                    options=Signal::derive(move || unit_options(&units.read()))
                    on_change=move |id| target.set(id)
                />
            </div>
            <div class=BUTTONS_CLASS>
                <Button
                    small=true
                    disabled=full
                    on:click=move |_| conditions.update(|conditions| conditions.push(blank()))
                >
                    {ADD_CONDITION}
                </Button>
                <Button small=true submit=true variant=ButtonVariant::Primary>
                    {ADD_RULE}
                </Button>
            </div>
            {hint}
        </form>
    }
}

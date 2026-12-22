use super::config::{
    HEADING_CLASS, ICON_SIZE, MISSING_UNIT, MOVE_DOWN, MOVE_UP, MUTED_CLASS, NO_RULES, NOTE_CLASS,
    REMOVE, RULE_ACTIONS_CLASS, RULE_CLASS, RULE_LIST_CLASS, RULE_PREFIX_CLASS, RULE_TEXT_CLASS,
    RULES_CLASS, RULES_HEADING, STORED_LOCALLY, rule_text,
};
use crate::components::button::Button;
use crate::icons::{self, Icon};
use crate::stores::{OrganiserRules, RuleMove};
use crate::view::keyed;
use leptos::prelude::*;
use oi_core::organiser::types::OrganiserRule;
use oi_core::storage::types::StorageUnit;

/// The account's rules in the order they are tried, with buttons to move and remove them.
#[component]
pub fn RuleList(rules: OrganiserRules, units: Signal<Vec<StorageUnit>>) -> impl IntoView {
    let empty = Memo::new(move |_| rules.rules.read().is_empty());
    let row = move |row: Signal<(usize, OrganiserRule)>| {
        view! { <RuleRow rules=rules units=units row=row /> }
    };
    let list = move || {
        if empty.get() {
            return view! { <p class=MUTED_CLASS>{NO_RULES}</p> }.into_any();
        }
        let numbered = Signal::derive(move || rules.rules.get().into_iter().enumerate().collect());
        let rows = keyed(
            numbered,
            |_, (_, rule): &(_, OrganiserRule)| rule.id.clone(),
            row,
        );
        view! { <ol class=RULE_LIST_CLASS>{rows}</ol> }.into_any()
    };
    view! {
        <section class=RULES_CLASS>
            <h2 class=HEADING_CLASS>{RULES_HEADING}</h2>
            {list}
            <p class=NOTE_CLASS>{STORED_LOCALLY}</p>
        </section>
    }
}

#[component]
fn RuleRow(
    rules: OrganiserRules,
    units: Signal<Vec<StorageUnit>>,
    row: Signal<(usize, OrganiserRule)>,
) -> impl IntoView {
    // Its key never changes: a row is told apart by it.
    let id = StoredValue::new(row.read_untracked().1.id.clone());
    let number = Memo::new(move |_| row.read().0 + 1);
    let is_last = Memo::new(move |_| number.get() == rules.rules.read().len());
    let text = move || {
        let row = row.read();
        let units = units.read();
        let unit = units.iter().find(|unit| unit.id == row.1.target_unit_id);
        let unit = unit.map_or(MISSING_UNIT, |unit| &unit.name);
        rule_text(&row.1.conditions, unit)
    };
    let shift = move |to| id.with_value(|id| rules.shift(id, to));
    view! {
        <li class=RULE_CLASS>
            <span class=RULE_TEXT_CLASS>
                <span class=RULE_PREFIX_CLASS>{number}"."</span>
                " "
                {text}
            </span>
            <span class=RULE_ACTIONS_CLASS>
                <Button
                    small=true
                    attr:aria-label=MOVE_UP
                    disabled=move || number.get() == 1
                    on:click=move |_| shift(RuleMove::Earlier)
                >
                    <Icon icon=&icons::ARROW_UP size=ICON_SIZE />
                </Button>
                <Button
                    small=true
                    attr:aria-label=MOVE_DOWN
                    disabled=is_last
                    on:click=move |_| shift(RuleMove::Later)
                >
                    <Icon icon=&icons::ARROW_DOWN size=ICON_SIZE />
                </Button>
                <Button
                    small=true
                    attr:aria-label=REMOVE
                    on:click=move |_| id.with_value(|id| rules.remove(id))
                >
                    <Icon icon=&icons::TRASH_2 size=ICON_SIZE />
                </Button>
            </span>
        </li>
    }
}

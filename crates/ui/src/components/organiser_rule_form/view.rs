use super::config::{
    ADD_CONDITION, ADD_RULE, CHOOSE_TARGET, CONDITION_KIND, HEADING, INVALID, KIND_WIDTH,
    PLACEHOLDER, REMOVE_CONDITION, TARGET, TARGET_WIDTH, VALUE, VALUE_HEIGHT, VALUE_WIDTH,
    kind_label,
};
use crate::components::button::{primary_button, small_button};
use crate::components::organiser_panel::heading;
use crate::components::select::{Select, SelectOption};
use crate::components::suggest_field::SuggestField;
use crate::components::text::{paragraph, text};
use crate::components::text_field::{FieldLook, FieldOptions, TextFieldEvent};
use crate::theme::{TypeScale, colors};
use gpui::{
    App, Context, Div, Entity, EventEmitter, IntoElement, Render, Role, SharedString, Subscription,
    Window, div, prelude::*, px,
};
use oi_core::items::listed_item::ListedItem;
use oi_core::organiser::config::{MAX_CONDITIONS_PER_RULE, MAX_VALUE_LENGTH};
use oi_core::organiser::types::{ConditionKind, OrganiserRule, RuleCondition};
use oi_core::storage::types::StorageUnit;
use oi_core::utils::js_text::js_trim;
use oi_core::utils::random_id::random_id;
use std::collections::BTreeSet;
use std::hash::{BuildHasher, RandomState};
use std::sync::Arc;

/// The values the user's own items have, to choose from.
#[derive(Default)]
pub struct Suggestions {
    categories: Vec<SharedString>,
    rarities: Vec<SharedString>,
    collections: Vec<SharedString>,
}

impl Suggestions {
    pub fn of(items: &[Arc<ListedItem>]) -> Self {
        fn sorted<'a>(values: impl Iterator<Item = &'a String>) -> Vec<SharedString> {
            let values: BTreeSet<&String> = values.filter(|value| !value.is_empty()).collect();
            let values = values.into_iter();
            values.map(|value| value.clone().into()).collect()
        }
        Self {
            categories: sorted(items.iter().map(|item| &item.category)),
            rarities: sorted(items.iter().filter_map(|item| item.rarity_name.as_ref())),
            collections: sorted(items.iter().flat_map(|item| &item.collections)),
        }
    }

    fn of_kind(&self, kind: ConditionKind) -> &[SharedString] {
        match kind {
            ConditionKind::Category => &self.categories,
            ConditionKind::Rarity => &self.rarities,
            ConditionKind::Collection => &self.collections,
            ConditionKind::Name => &[],
        }
    }
}

struct Row {
    kind: ConditionKind,
    value: Entity<SuggestField>,
    _watch: Subscription,
}

/// Emits a rule once it is complete and the user adds it, and starts afresh.
pub struct RuleForm {
    units: Vec<SelectOption<String>>,
    suggestions: Suggestions,
    /// Never without one.
    rows: Vec<Row>,
    /// A unit's id; empty until one is chosen.
    target: String,
    /// The user tried to add the rule, so what is missing is said.
    touched: bool,
}

impl EventEmitter<OrganiserRule> for RuleForm {}

impl RuleForm {
    pub fn new(
        units: &[StorageUnit],
        suggestions: Suggestions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut form = Self {
            units: targets(units),
            suggestions,
            rows: Vec::new(),
            target: String::new(),
            touched: false,
        };
        form.add_row(window, cx);
        form
    }

    pub fn set_units(&mut self, units: &[StorageUnit], cx: &mut Context<Self>) {
        self.units = targets(units);
        cx.notify();
    }

    pub fn set_suggestions(&mut self, suggestions: Suggestions, cx: &mut Context<Self>) {
        self.suggestions = suggestions;
        for row in &self.rows {
            let known = self.suggestions.of_kind(row.kind);
            row.value
                .update(cx, |value, cx| value.set_suggestions(known, cx));
        }
        cx.notify();
    }

    fn add_row(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let kind = ConditionKind::Category;
        let options = FieldOptions {
            placeholder: PLACEHOLDER.into(),
            look: FieldLook::Inline(VALUE_HEIGHT),
            max_length: Some(MAX_VALUE_LENGTH),
            ..FieldOptions::new(VALUE)
        };
        let known = self.suggestions.of_kind(kind);
        let value = cx.new(|cx| SuggestField::new(options, known, window, cx));
        let watch = cx.subscribe_in(&value, window, |this, _, event, window, cx| match event {
            TextFieldEvent::Changed(_) => cx.notify(),
            TextFieldEvent::Submitted => this.submit(window, cx),
        });
        self.rows.push(Row {
            kind,
            value,
            _watch: watch,
        });
        cx.notify();
    }

    fn set_kind(&mut self, index: usize, kind: ConditionKind, cx: &mut Context<Self>) {
        let Some(row) = self.rows.get_mut(index) else {
            return;
        };
        row.kind = kind;
        let known = self.suggestions.of_kind(kind);
        row.value
            .update(cx, |value, cx| value.set_suggestions(known, cx));
        cx.notify();
    }

    /// The rule as it stands; `None` while something is missing.
    fn rule(&self, cx: &App) -> Option<OrganiserRule> {
        let conditions = self.rows.iter().map(|row| {
            let value = js_trim(&row.value.read(cx).text(cx)).to_owned();
            let kind = row.kind;
            (!value.is_empty()).then_some(RuleCondition { kind, value })
        });
        let conditions = conditions.collect::<Option<Vec<_>>>()?;
        (!self.target.is_empty()).then(|| OrganiserRule {
            id: new_id(),
            target_unit_id: self.target.clone(),
            conditions,
        })
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let rule = self.rule(cx);
        self.touched = rule.is_none();
        if let Some(rule) = rule {
            cx.emit(rule);
            // The first field stays, and with it the focus of a user who pressed Enter there.
            self.rows.truncate(1);
            self.set_kind(0, ConditionKind::Category, cx);
            if let Some(row) = self.rows.first() {
                row.value
                    .update(cx, |value, cx| value.set_text("", window, cx));
            }
            self.target.clear();
        }
        cx.notify();
    }

    fn row(&self, index: usize, row: &Row, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let kinds = ConditionKind::ALL
            .iter()
            .map(|kind| SelectOption::new(*kind, kind_label(*kind)));
        let choose = cx.listener(move |this, kind, _, cx| this.set_kind(index, *kind, cx));
        let kinds: Vec<_> = kinds.collect();
        let kind = Select::new("kind", CONDITION_KIND, kinds, row.kind, choose);
        let remove = (self.rows.len() > 1).then(|| {
            small_button("remove", REMOVE_CONDITION, false, cx)
                .child(text(REMOVE_CONDITION))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.rows.remove(index);
                    cx.notify();
                }))
        });
        let value = div()
            .flex_1()
            .min_w(px(0.0))
            .max_w(VALUE_WIDTH)
            .child(row.value.clone());
        line()
            .id(("condition", row.value.entity_id()))
            .child(div().flex_none().w(KIND_WIDTH).child(kind))
            .child(value)
            .children(remove)
    }

    fn target(&self, cx: &mut Context<Self>) -> Div {
        let choose = cx.listener(|this, unit: &String, _, cx| {
            this.target.clone_from(unit);
            cx.notify();
        });
        let options = self.units.clone();
        let select = Select::new("target", TARGET, options, self.target.clone(), choose);
        line()
            .child(text(TARGET).text_color(colors(cx).muted_foreground))
            .child(div().flex_none().w(TARGET_WIDTH).child(select))
    }
}

fn line() -> Div {
    div().flex().flex_wrap().items_center().gap(px(8.0))
}

fn targets(units: &[StorageUnit]) -> Vec<SelectOption<String>> {
    let units = units
        .iter()
        .map(|unit| SelectOption::new(unit.id.clone(), unit.name.clone()));
    [SelectOption::new(String::new(), CHOOSE_TARGET)]
        .into_iter()
        .chain(units)
        .collect()
}

/// Every [`RandomState`] has keys of its own, which the system gave. That is enough for ids that
/// only have to differ within one list.
fn new_id() -> String {
    let half = || RandomState::new().hash_one(0_u8).to_le_bytes();
    let mut bytes = [0; 16];
    bytes[..8].copy_from_slice(&half());
    bytes[8..].copy_from_slice(&half());
    random_id(bytes)
}

impl Render for RuleForm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.rows.iter().enumerate();
        let rows: Vec<_> = rows.map(|(index, row)| self.row(index, row, cx)).collect();
        let is_full = self.rows.len() >= MAX_CONDITIONS_PER_RULE;
        let more = small_button("add-condition", ADD_CONDITION, is_full, cx)
            .child(text(ADD_CONDITION))
            .when(!is_full, |button| {
                button.on_click(cx.listener(|this, _, window, cx| this.add_row(window, cx)))
            });
        let add = primary_button("add-rule", ADD_RULE, false, cx)
            .flex_none()
            .h(px(28.0))
            .px(px(8.0))
            .type_xs()
            .child(text(ADD_RULE))
            .on_click(cx.listener(|this, _, window, cx| this.submit(window, cx)));
        let error = (self.touched && self.rule(cx).is_none()).then(|| {
            div()
                .id("invalid")
                .role(Role::Alert)
                .aria_label(INVALID)
                .type_sm()
                .text_color(colors(cx).destructive)
                .child(paragraph(INVALID, None))
        });
        let target = self.target(cx);
        div()
            .id("rule-form")
            .role(Role::Form)
            .aria_label(HEADING)
            .flex()
            .flex_none()
            .flex_col()
            .gap(px(8.0))
            .child(heading(HEADING))
            .children(rows)
            .child(target)
            .child(line().child(more).child(add))
            .children(error)
    }
}

use super::config::{DESCRIPTION, ITEMS_UNAVAILABLE, TITLE};
use crate::components::organiser_rule_form::{RuleForm, Suggestions};
use crate::components::plan_preview::plan_preview;
use crate::components::scroll_region::{rest_of_page, scrollable};
use crate::components::text::paragraph;
use crate::state::{read_rules, write_rules};
use crate::theme::colors;
use gpui::{
    Context, Entity, FocusHandle, IntoElement, Render, Role, ScrollHandle, SharedString,
    Subscription, Window, div, prelude::*, px,
};
use oi_core::items::listed_inventory::ListedInventory;
use oi_core::organiser::plan::compute_plan;
use oi_core::organiser::rules::add_rule;
use oi_core::organiser::types::{MovePlan, OrganiserRule, PlanInput, PlannerItem};
use oi_core::storage::types::StorageUnit;
use std::rc::Rc;

/// What there is to organise.
pub struct Organised {
    pub account_id: String,
    /// While there are several accounts.
    pub account_name: Option<SharedString>,
    /// The account moves items already.
    pub busy: bool,
    pub units: Vec<StorageUnit>,
    /// `None` while the items load.
    pub inventory: Option<Rc<ListedInventory>>,
}

/// The organiser of one account. The page gives it what the account has now.
pub struct OrganiserPanel {
    pub(super) now: Organised,
    pub(super) rules: Vec<OrganiserRule>,
    pub(super) plan: MovePlan,
    pub(super) run_button: FocusHandle,
    form: Entity<RuleForm>,
    scroll: ScrollHandle,
    _watch: Subscription,
}

impl OrganiserPanel {
    pub fn new(now: Organised, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let suggestions = suggestions(&now);
        let form = cx.new(|cx| RuleForm::new(&now.units, suggestions, window, cx));
        let rules = rules_of(&now, cx);
        Self {
            plan: plan(&now, &rules),
            rules,
            now,
            run_button: cx.focus_handle().tab_index(0).tab_stop(true),
            _watch: cx.subscribe(&form, |this, _, rule, cx| {
                if let Some(rules) = add_rule(&this.rules, Clone::clone(rule)) {
                    this.save(rules, cx);
                }
            }),
            form,
            scroll: ScrollHandle::new(),
        }
    }

    pub fn set(&mut self, now: Organised, cx: &mut Context<Self>) {
        let before = std::mem::replace(&mut self.now, now);
        cx.notify();
        let same_units = before.units == self.now.units;
        let same_items = match (&before.inventory, &self.now.inventory) {
            (Some(before), Some(now)) => Rc::ptr_eq(before, now),
            (None, None) => true,
            _ => false,
        };
        if same_units && same_items {
            return;
        }
        if !same_units {
            let units = &self.now.units;
            self.form.update(cx, |form, cx| form.set_units(units, cx));
        }
        if !same_items {
            let suggestions = suggestions(&self.now);
            self.form
                .update(cx, |form, cx| form.set_suggestions(suggestions, cx));
        }
        // Rules from before they were per account belong to whoever has all of their units.
        if self.rules.is_empty() {
            self.rules = rules_of(&self.now, cx);
        }
        self.plan = plan(&self.now, &self.rules);
    }

    pub(super) fn save(&mut self, rules: Vec<OrganiserRule>, cx: &mut Context<Self>) {
        write_rules(&self.now.account_id, &rules, cx);
        self.plan = plan(&self.now, &rules);
        self.rules = rules;
        cx.notify();
    }
}

fn rules_of(now: &Organised, cx: &gpui::App) -> Vec<OrganiserRule> {
    let units = now.units.iter().map(|unit| unit.id.as_str()).collect();
    read_rules(&now.account_id, &units, cx)
}

fn suggestions(now: &Organised) -> Suggestions {
    let inventory = now.inventory.as_ref();
    inventory.map_or_else(Suggestions::default, |inventory| {
        Suggestions::of(&inventory.items)
    })
}

fn plan(now: &Organised, rules: &[OrganiserRule]) -> MovePlan {
    let items = now.inventory.iter().flat_map(|inventory| &inventory.items);
    let items: Vec<PlannerItem<'_>> = items.map(|item| PlannerItem::from(&***item)).collect();
    compute_plan(&PlanInput {
        items: &items,
        units: &now.units,
        rules,
    })
}

impl Render for OrganiserPanel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let muted = colors(cx).muted_foreground;
        let preview = if self.now.inventory.is_some() {
            plan_preview(&self.plan, &self.rules, cx).into_any_element()
        } else {
            let words = paragraph(ITEMS_UNAVAILABLE, None);
            words.flex_none().text_color(muted).into_any_element()
        };
        let organiser = div()
            .id("organiser")
            .role(Role::Group)
            .aria_label(TITLE)
            .flex()
            .flex_col()
            .gap(px(20.0))
            .child(paragraph(DESCRIPTION, None).flex_none().text_color(muted))
            .child(self.rule_list(cx))
            .child(self.form.clone())
            .child(preview)
            .child(self.run_row(cx));
        rest_of_page(scrollable(organiser, &self.scroll))
    }
}

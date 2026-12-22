//! The list of rules, in the order they are tried.

use super::config::{
    ICON_SIZE, MISSING_UNIT, MOVE_DOWN, MOVE_UP, NO_RULES, REMOVE, RULES, STORED_LOCALLY, number,
    rule_text,
};
use super::panel::OrganiserPanel;
use super::{heading, note};
use crate::assets::icons;
use crate::components::button::small_button;
use crate::components::icon::icon;
use crate::components::text::{named, paragraph, text, truncated};
use crate::theme::{TypeScale, colors};
use gpui::{Context, Div, SharedString, Stateful, div, prelude::*, px};
use oi_core::organiser::rules::{RuleMove, move_rule, remove_rule};
use oi_core::organiser::types::OrganiserRule;

impl OrganiserPanel {
    pub(super) fn rule_list(&self, cx: &mut Context<Self>) -> Div {
        let rules = div().flex().flex_none().flex_col().gap(px(8.0));
        let rules = rules.child(heading(RULES));
        let rules = if self.rules.is_empty() {
            let words = paragraph(NO_RULES, None);
            rules.child(words.text_color(colors(cx).muted_foreground))
        } else {
            let rows = self.rules.iter().enumerate();
            let rows: Vec<_> = rows
                .map(|(index, rule)| self.rule(index, rule, cx))
                .collect();
            rules.child(div().flex().flex_col().gap(px(4.0)).children(rows))
        };
        rules.child(note(STORED_LOCALLY, cx))
    }

    fn rule(&self, index: usize, rule: &OrganiserRule, cx: &mut Context<Self>) -> Stateful<Div> {
        let mut units = self.now.units.iter();
        let unit = units.find(|unit| unit.id == rule.target_unit_id);
        let unit = unit.map_or(MISSING_UNIT, |unit| &unit.name);
        let words = div()
            .flex()
            .flex_1()
            .min_w(px(0.0))
            .gap(px(4.0))
            .child(
                text(number(index))
                    .flex_none()
                    .tabular()
                    .text_color(colors(cx).muted_foreground),
            )
            .child(truncated(rule_text(rule, unit)));
        let is_last = index + 1 == self.rules.len();
        let moves = |direction| {
            let id = rule.id.clone();
            move |this: &mut Self, cx: &mut Context<Self>| {
                if let Some(rules) = move_rule(&this.rules, &id, direction) {
                    this.save(rules, cx);
                }
            }
        };
        let id = rule.id.clone();
        let remove = move |this: &mut Self, cx: &mut Context<Self>| {
            this.save(remove_rule(&this.rules, &id), cx);
        };
        let up = rule_button(
            "up",
            MOVE_UP,
            icons::ARROW_UP,
            index == 0,
            cx,
            moves(RuleMove::Earlier),
        );
        let down = rule_button(
            "down",
            MOVE_DOWN,
            icons::ARROW_DOWN,
            is_last,
            cx,
            moves(RuleMove::Later),
        );
        let remove = rule_button("remove", REMOVE, icons::TRASH, false, cx, remove);
        div()
            .id(SharedString::from(rule.id.clone()))
            .flex()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .rounded(px(4.0))
            .border_1()
            .border_color(colors(cx).border)
            .px(px(12.0))
            .py(px(6.0))
            .type_sm()
            .child(words)
            .child(
                div()
                    .flex()
                    .flex_none()
                    .gap(px(4.0))
                    .child(up)
                    .child(down)
                    .child(remove),
            )
    }
}

fn rule_button(
    id: &'static str,
    label: &'static str,
    drawing: &'static str,
    disabled: bool,
    cx: &mut Context<OrganiserPanel>,
    act: impl Fn(&mut OrganiserPanel, &mut Context<OrganiserPanel>) + 'static,
) -> Stateful<Div> {
    let drawing = icon(drawing, ICON_SIZE, colors(cx).foreground);
    small_button(id, label, disabled, cx)
        .child(named(&label.into()).child(drawing))
        .when(!disabled, |button| {
            button.on_click(cx.listener(move |this, _, _, cx| act(this, cx)))
        })
}

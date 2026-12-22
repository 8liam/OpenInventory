use super::config::{
    BULLET, HEADING, INVENTORY_NOTE, NO_CHANGES, NO_MATCHES, NO_RULES, NOTHING_TO_MOVE, PROBLEMS,
    RULES, STEPS, UNITS, problem, rule, step, summary, unit,
};
use crate::components::organiser_panel::{heading, note};
use crate::components::text::{paragraph, text};
use crate::theme::{TypeScale, colors};
use gpui::{App, Div, FontWeight, Hsla, Role, SharedString, Stateful, div, prelude::*, px};
use oi_core::organiser::types::{MovePlan, OrganiserRule, ProblemSeverity};

pub fn plan_preview(plan: &MovePlan, rules: &[OrganiserRule], cx: &App) -> Stateful<Div> {
    let muted = colors(cx).muted_foreground;
    let section = div()
        .id("plan")
        .role(Role::Region)
        .aria_label(HEADING)
        .flex()
        .flex_none()
        .flex_col()
        .gap(px(12.0))
        .child(heading(HEADING));
    if rules.is_empty() {
        return section.child(paragraph(NO_RULES, None).text_color(muted));
    }
    let section = section.children(problems(plan, rules, cx));
    let section = if plan.items_to_move == 0 {
        let matches_nothing = plan.rule_reports.iter().all(|report| report.matched == 0);
        let words = if matches_nothing {
            NO_MATCHES
        } else {
            NOTHING_TO_MOVE
        };
        section.child(paragraph(words, None).text_color(muted))
    } else {
        let is_via_inventory = plan.steps.iter().any(|step| step.via_inventory);
        let steps = plan.steps.iter().enumerate();
        let steps = steps.map(|(index, now)| marked(format!("{}.", index + 1), step(now), muted));
        section
            .child(paragraph(summary(plan), None).tabular())
            .children(is_via_inventory.then(|| note(INVENTORY_NOTE, cx)))
            .child(list("steps", STEPS, steps, cx))
            .child(list(
                "units",
                UNITS,
                plan.unit_changes.iter().map(|change| line(unit(change))),
                cx,
            ))
    };
    let reports = plan.rule_reports.iter().enumerate();
    let reports = reports.map(|(index, report)| line(rule(index + 1, report)));
    section
        .child(list("rules", RULES, reports, cx))
        .child(note(NO_CHANGES, cx))
}

fn subheading(words: &'static str) -> Div {
    text(words).type_sm().font_weight(FontWeight::MEDIUM)
}

fn line(words: impl Into<SharedString>) -> Div {
    paragraph(words, None).tabular()
}

/// A line of a list with its number or its dot in front.
fn marked(mark: impl Into<SharedString>, words: String, mark_color: Hsla) -> Div {
    let mark = div()
        .flex_none()
        .w(px(20.0))
        .pr(px(6.0))
        .text_right()
        .tabular()
        .text_color(mark_color)
        .child(mark.into());
    div()
        .flex()
        .child(mark)
        .child(line(words).flex_1().min_w(px(0.0)))
}

fn list(
    id: &'static str,
    title: &'static str,
    lines: impl Iterator<Item = Div>,
    cx: &App,
) -> Stateful<Div> {
    let lines = div()
        .flex()
        .flex_col()
        .gap(px(2.0))
        .mt(px(4.0))
        .type_sm()
        .text_color(colors(cx).muted_foreground)
        .children(lines);
    div()
        .id(id)
        .role(Role::List)
        .aria_label(title)
        .child(subheading(title))
        .child(lines)
}

fn problems(plan: &MovePlan, rules: &[OrganiserRule], cx: &App) -> Option<Stateful<Div>> {
    if plan.problems.is_empty() {
        return None;
    }
    let colors = colors(cx);
    let number = |id: &str| {
        let place = rules.iter().position(|rule| rule.id == id);
        place.map_or(0, |place| place + 1)
    };
    let words = plan.problems.iter().map(|found| {
        let color = match found.severity() {
            ProblemSeverity::Error => colors.destructive,
            ProblemSeverity::Warning => colors.warning,
        };
        (problem(found, number), color)
    });
    let words: Vec<_> = words.collect();
    let all: Vec<_> = words.iter().map(|(words, _)| words.as_str()).collect();
    let lines = words
        .iter()
        .map(|(words, color)| marked(BULLET, words.clone(), *color).text_color(*color));
    let section = div()
        .id("problems")
        .role(Role::Alert)
        .aria_label(all.join(" "))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(subheading(PROBLEMS))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .type_sm()
                .children(lines),
        );
    Some(section)
}

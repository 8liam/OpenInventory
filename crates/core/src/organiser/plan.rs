use std::collections::{HashMap, HashSet};

use super::config::gc_actions_per_move;
use super::matching::{ItemTexts, RuleMatcher};
use super::schedule::{Schedule, schedule};
use super::types::{
    MovePlan, OrganiserRule, PlanInput, PlanProblem, PlannerItem, ProblemSeverity, RuleReport,
    UnitChange,
};
use crate::storage::config::storage_limits::UNIT_CAPACITY;

/// An item a rule wants somewhere else. Candidates are kept in item order.
#[derive(Clone, Copy)]
pub(super) struct Candidate<'a> {
    pub(super) item: PlannerItem<'a>,
    pub(super) rule_index: usize,
    /// The item's place in the list; with `rule_index` it orders who wins scarce room.
    order: usize,
    pub(super) to: &'a str,
}

impl Candidate<'_> {
    /// Lowest first: earlier rule, then earlier in the item list.
    pub(super) const fn priority(&self) -> (usize, usize) {
        (self.rule_index, self.order)
    }
}

#[derive(Default)]
struct RuleTally {
    matched: usize,
    in_place: usize,
}

/// What the rules want, before checking for room.
struct Claims<'a> {
    candidates: Vec<Candidate<'a>>,
    /// By rule id: rules that share an id share a count.
    tallies: HashMap<&'a str, RuleTally>,
}

fn claim_items<'a>(input: &PlanInput<'a>) -> Claims<'a> {
    let unit_ids: HashSet<&str> = input.units.iter().map(|unit| unit.id.as_str()).collect();
    let usable: Vec<(usize, &'a OrganiserRule, RuleMatcher)> = input
        .rules
        .iter()
        .enumerate()
        .filter(|(_, rule)| unit_ids.contains(rule.target_unit_id.as_str()))
        .map(|(index, rule)| (index, rule, RuleMatcher::new(rule)))
        .collect();
    let mut claims = Claims {
        candidates: Vec::new(),
        tallies: HashMap::new(),
    };
    for (order, item) in input.items.iter().enumerate() {
        let texts = ItemTexts::new(item);
        let hit = usable.iter().find(|(_, _, rule)| rule.matches(&texts));
        let Some(&(rule_index, rule, _)) = hit else {
            continue;
        };
        let tally = claims.tallies.entry(&rule.id).or_default();
        tally.matched += 1;
        if rule.target_unit_id == item.location_id {
            tally.in_place += 1;
        } else {
            claims.candidates.push(Candidate {
                item: *item,
                rule_index,
                order,
                to: &rule.target_unit_id,
            });
        }
    }
    claims
}

/// Drops the lowest-priority incoming items of any unit that would overflow, until stable. A
/// dropped item stays where it is, which can overflow *its* unit in turn. Returns what was dropped,
/// in order.
fn reject_overflow<'a>(
    input: &PlanInput<'a>,
    candidates: &mut Vec<Candidate<'a>>,
) -> Vec<Candidate<'a>> {
    let mut delta: HashMap<&str, i64> = HashMap::new();
    // What each unit still gets, lowest priority last. A full unit can turn thousands away, so
    // finding the next one must not mean going through all of them.
    let mut incoming: HashMap<&str, Vec<Candidate<'a>>> = HashMap::new();
    for candidate in &*candidates {
        *delta.entry(candidate.to).or_default() += 1;
        *delta.entry(candidate.item.location_id).or_default() -= 1;
        incoming.entry(candidate.to).or_default().push(*candidate);
    }
    for waiting in incoming.values_mut() {
        waiting.sort_unstable_by_key(Candidate::priority);
    }
    let mut rejected = Vec::new();
    loop {
        let lowest = input
            .units
            .iter()
            .filter(|unit| {
                let change = delta.get(unit.id.as_str()).copied().unwrap_or_default();
                i64::from(unit.item_count) + change > i64::from(UNIT_CAPACITY)
            })
            .find_map(|unit| incoming.get_mut(unit.id.as_str())?.pop());
        let Some(dropped) = lowest else {
            break;
        };
        *delta.entry(dropped.to).or_default() -= 1;
        *delta.entry(dropped.item.location_id).or_default() += 1;
        rejected.push(dropped);
    }
    let dropped: HashSet<usize> = rejected.iter().map(|candidate| candidate.order).collect();
    candidates.retain(|candidate| !dropped.contains(&candidate.order));
    rejected
}

/// One problem per unit that had no room, in the order they first turned an item away.
fn full_units(input: &PlanInput<'_>, rejected: &[Candidate<'_>]) -> Vec<PlanProblem> {
    let mut turned_away: Vec<(&str, usize)> = Vec::new();
    for candidate in rejected {
        match turned_away
            .iter_mut()
            .find(|(unit, _)| *unit == candidate.to)
        {
            Some((_, count)) => *count += 1,
            None => turned_away.push((candidate.to, 1)),
        }
    }
    turned_away
        .into_iter()
        .filter_map(|(unit_id, unplaced)| {
            Some(PlanProblem::TargetFull {
                unit_id: unit_id.to_owned(),
                unit_name: input.unit(unit_id)?.name.clone(),
                unplaced,
            })
        })
        .collect()
}

/// Problems that show before any item is looked at.
fn setup_problems(input: &PlanInput<'_>) -> Vec<PlanProblem> {
    let unloaded = input.units.iter().filter(|unit| !unit.loaded);
    let unloaded = unloaded.map(|unit| PlanProblem::UnitNotLoaded {
        unit_id: unit.id.clone(),
        unit_name: unit.name.clone(),
    });
    let rules = input.rules.iter();
    let missing = rules.filter(|rule| input.unit(&rule.target_unit_id).is_none());
    let missing = missing.map(|rule| PlanProblem::TargetMissing {
        rule_id: rule.id.clone(),
    });
    unloaded.chain(missing).collect()
}

/// Items per rule id.
fn count_by_rule(
    rules: &[OrganiserRule],
    rule_indexes: impl Iterator<Item = usize>,
) -> HashMap<&str, usize> {
    let mut counts = HashMap::new();
    for rule in rule_indexes.filter_map(|index| rules.get(index)) {
        *counts.entry(rule.id.as_str()).or_default() += 1;
    }
    counts
}

fn unit_changes(input: &PlanInput<'_>, schedule: &Schedule<'_>) -> Vec<UnitChange> {
    input
        .units
        .iter()
        .map(|unit| {
            let traffic = schedule.traffic(&unit.id);
            UnitChange {
                unit_id: unit.id.clone(),
                name: unit.name.clone(),
                before: i64::from(unit.item_count),
                after: schedule.count(&unit.id),
                incoming: traffic.incoming,
                outgoing: traffic.outgoing,
            }
        })
        .filter(|change| change.incoming > 0 || change.outgoing > 0)
        .collect()
}

/// Computes what a set of rules would move, without touching anything.
///
/// The first matching rule decides an item's destination; items already there stay out of the plan.
/// Capacity is checked against the same rule the server applies (a unit never holds more than
/// [`UNIT_CAPACITY`]), counting room freed by items that leave. Whatever doesn't fit stays put and
/// is reported. Steps are ordered so each one fits at the moment it runs, inventory pulls first
/// (they free nothing but never need room), and unit-to-unit moves are marked as passing through
/// the inventory.
pub fn compute_plan(input: &PlanInput<'_>) -> MovePlan {
    let Claims {
        mut candidates,
        tallies,
    } = claim_items(input);
    let rejected = reject_overflow(input, &mut candidates);
    let schedule = schedule(input, candidates);

    let mut problems = setup_problems(input);
    problems.extend(full_units(input, &rejected));
    let stuck = schedule.stuck_rules.len();
    if stuck > 0 {
        problems.push(PlanProblem::SwapBlocked { unplaced: stuck });
    }

    let moved = count_by_rule(input.rules, schedule.moved_rules.iter().copied());
    let turned_away = rejected.iter().map(|candidate| candidate.rule_index);
    let unplaced = turned_away.chain(schedule.stuck_rules.iter().copied());
    let unplaced = count_by_rule(input.rules, unplaced);
    let rule_reports = input.rules.iter().map(|rule| {
        let id = rule.id.as_str();
        let tally = tallies.get(id);
        RuleReport {
            rule_id: rule.id.clone(),
            matched: tally.map_or(0, |tally| tally.matched),
            already_in_place: tally.map_or(0, |tally| tally.in_place),
            moving: moved.get(id).copied().unwrap_or_default(),
            unplaced: unplaced.get(id).copied().unwrap_or_default(),
        }
    });

    let steps = schedule.steps.iter();
    let items_to_move = steps.clone().map(|step| step.item_ids.len()).sum();
    let gc_actions = steps.map(|step| {
        let actions = if step.via_inventory {
            gc_actions_per_move::VIA_INVENTORY
        } else {
            gc_actions_per_move::DIRECT
        };
        step.item_ids.len() * actions
    });
    let mut severities = problems.iter().map(PlanProblem::severity);
    let blocked = severities.any(|severity| severity == ProblemSeverity::Error);
    MovePlan {
        items_to_move,
        gc_actions: gc_actions.sum(),
        unit_changes: unit_changes(input, &schedule),
        rule_reports: rule_reports.collect(),
        steps: schedule.steps,
        problems,
        blocked,
        executable: items_to_move > 0 && !blocked,
    }
}

use std::collections::HashMap;

use super::config::MAX_PLAN_STEPS;
use super::plan::Candidate;
use super::types::{PlanInput, PlanStep};
use crate::items::types::INVENTORY_LOCATION_ID;
use crate::storage::config::storage_limits::{MAX_ITEMS_PER_TRANSFER, UNIT_CAPACITY};

/// What the plan calls the loose inventory.
const INVENTORY_NAME: &str = "Inventory";

#[derive(Clone, Copy, Default)]
pub(super) struct Traffic {
    pub(super) incoming: usize,
    pub(super) outgoing: usize,
}

/// The steps that can run, and what they leave behind.
#[derive(Default)]
pub(super) struct Schedule<'a> {
    pub(super) steps: Vec<PlanStep>,
    counts: HashMap<&'a str, i64>,
    traffic: HashMap<&'a str, Traffic>,
    /// The rule index of every item moved.
    pub(super) moved_rules: Vec<usize>,
    /// The rule index of every item that never found room at the moment it was needed.
    pub(super) stuck_rules: Vec<usize>,
}

/// Items waiting to go from one place to another, highest priority first.
struct Queue<'a> {
    from: &'a str,
    to: &'a str,
    waiting: Vec<Candidate<'a>>,
}

impl<'a> Schedule<'a> {
    /// How many items the unit holds after the steps so far.
    pub(super) fn count(&self, unit_id: &str) -> i64 {
        self.counts.get(unit_id).copied().unwrap_or_default()
    }

    pub(super) fn traffic(&self, unit_id: &str) -> Traffic {
        self.traffic.get(unit_id).copied().unwrap_or_default()
    }

    /// Items the queue's destination has room for right now.
    fn room(&self, queue: &Queue<'_>) -> usize {
        let room = i64::from(UNIT_CAPACITY) - self.count(queue.to);
        usize::try_from(room).unwrap_or_default()
    }

    fn fits(&self, queue: &Queue<'_>) -> bool {
        self.room(queue) >= queue.waiting.len()
    }

    /// The queue to run next: a whole one from the inventory, else any whole one, else the first
    /// with some room.
    fn pick_next(&self, queues: &[Queue<'_>]) -> Option<usize> {
        let runnable = |queue: &Queue<'_>| !queue.waiting.is_empty() && self.room(queue) > 0;
        let whole = |queue: &Queue<'_>| runnable(queue) && self.fits(queue);
        queues
            .iter()
            .position(|queue| whole(queue) && queue.from == INVENTORY_LOCATION_ID)
            .or_else(|| queues.iter().position(whole))
            .or_else(|| queues.iter().position(runnable))
    }

    fn run(&mut self, input: &PlanInput<'_>, queue: &mut Queue<'a>) {
        let size = queue
            .waiting
            .len()
            .min(self.room(queue))
            .min(MAX_ITEMS_PER_TRANSFER);
        let chunk: Vec<Candidate<'a>> = queue.waiting.drain(..size).collect();
        let Queue { from, to, .. } = *queue;
        let via_inventory = from != INVENTORY_LOCATION_ID;
        let name_of = |id: &str| match input.unit(id) {
            _ if id == INVENTORY_LOCATION_ID => INVENTORY_NAME.to_owned(),
            Some(unit) => unit.name.clone(),
            None => id.to_owned(),
        };
        self.steps.push(PlanStep {
            from: from.to_owned(),
            to: to.to_owned(),
            from_name: name_of(from),
            to_name: name_of(to),
            item_ids: chunk.iter().map(|entry| entry.item.id.to_owned()).collect(),
            via_inventory,
        });
        let moved = i64::try_from(size).unwrap_or(i64::MAX);
        *self.counts.entry(to).or_default() += moved;
        self.traffic.entry(to).or_default().incoming += size;
        if via_inventory {
            *self.counts.entry(from).or_default() -= moved;
            self.traffic.entry(from).or_default().outgoing += size;
        }
        self.moved_rules
            .extend(chunk.iter().map(|entry| entry.rule_index));
    }
}

/// One queue per pair of places, in the order their highest-priority items come.
fn queues_of(mut candidates: Vec<Candidate<'_>>) -> Vec<Queue<'_>> {
    candidates.sort_by_key(Candidate::priority);
    let mut queues: Vec<Queue<'_>> = Vec::new();
    for candidate in candidates {
        let (from, to) = (candidate.item.location_id, candidate.to);
        match queues
            .iter_mut()
            .find(|queue| queue.from == from && queue.to == to)
        {
            Some(queue) => queue.waiting.push(candidate),
            None => queues.push(Queue {
                from,
                to,
                waiting: vec![candidate],
            }),
        }
    }
    queues
}

/// Simulates the units' counts and emits steps that fit at the moment they run.
pub(super) fn schedule<'a>(input: &PlanInput<'a>, candidates: Vec<Candidate<'a>>) -> Schedule<'a> {
    let mut queues = queues_of(candidates);
    let units = input.units.iter();
    let mut schedule = Schedule {
        counts: units
            .map(|unit| (unit.id.as_str(), i64::from(unit.item_count)))
            .collect(),
        ..Schedule::default()
    };
    while schedule.steps.len() < MAX_PLAN_STEPS {
        let next = schedule.pick_next(&queues);
        let Some(queue) = next.and_then(|at| queues.get_mut(at)) else {
            break;
        };
        schedule.run(input, queue);
    }
    let left = queues.iter().flat_map(|queue| &queue.waiting);
    schedule.stuck_rules = left.map(|candidate| candidate.rule_index).collect();
    schedule
}

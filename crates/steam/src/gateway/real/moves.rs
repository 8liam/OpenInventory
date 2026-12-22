//! Running a transfer, or an organiser plan as one cancellable job.

use std::sync::Arc;

use oi_core::organiser::types::{PlanRequest, PlanRequestStep};
use oi_core::storage::types::{PlanProgress, TransferFailure, TransferRequest, TransferState};

use super::super::config::{PLAN_NAME, TRANSFER_NAME, message};
use super::super::request::{MoveStep, count, distinct};
use super::context::Context;
use super::prepare::{Place, PreparedTransfer};
use super::task::GcTask;
use super::transfer::{TransferJob, TransferOutcome};
use super::units::LoadError;
use crate::gateway::UserFacingError;
use crate::{GcItem, ItemId};

/// The first step is validated up front (so a bad plan is an HTTP error). Later steps are
/// validated against live state when they start, and a step that has gone stale is reported as a
/// failure while the rest carry on.
#[derive(Debug, PartialEq)]
pub(super) struct Moves {
    first: PreparedTransfer,
    later: Vec<PlanRequestStep>,
    total: u32,
    /// How many steps the plan has; `None` for a single transfer.
    plan_steps: Option<u32>,
}

/// Where a run of moves is.
#[derive(Default)]
struct Progress {
    done: u32,
    failures: Vec<TransferFailure>,
    cancelled: bool,
}

impl Moves {
    pub(super) fn transfer(
        context: &Context,
        request: &TransferRequest,
    ) -> Result<Self, UserFacingError> {
        let first = context.prepare(MoveStep {
            from: &request.from,
            to: &request.to,
            item_ids: &request.item_ids,
        })?;
        Ok(Self {
            total: count(first.items.len()),
            first,
            later: Vec::new(),
            plan_steps: None,
        })
    }

    pub(super) fn plan(context: &Context, request: PlanRequest) -> Result<Self, UserFacingError> {
        let items = request
            .steps
            .iter()
            .map(|step| distinct(&step.item_ids).len());
        let total = count(items.sum());
        let plan_steps = Some(count(request.steps.len()));
        let mut steps = request.steps.into_iter();
        let first = steps
            .next()
            .ok_or_else(|| UserFacingError::bad_request(message::EMPTY_PLAN))?;
        Ok(Self {
            first: context.prepare(step_of(&first))?,
            later: steps.collect(),
            total,
            plan_steps,
        })
    }

    fn running(&self, now: &PreparedTransfer, step: u32, done: u32) -> TransferState {
        TransferState::Running {
            total: self.total,
            done,
            from_name: now.from_name.clone(),
            to_name: now.to_name.clone(),
            plan: self.plan_steps.map(|steps| PlanProgress { step, steps }),
        }
    }

    pub(super) fn started(&self) -> TransferState {
        self.running(&self.first, 1, 0)
    }

    fn finished(&self, last: &PreparedTransfer, progress: Progress) -> TransferState {
        TransferState::Finished {
            total: self.total,
            done: progress.done,
            from_name: last.from_name.clone(),
            to_name: last.to_name.clone(),
            cancelled: progress.cancelled,
            failures: progress.failures,
            plan: self
                .plan_steps
                .map(|steps| PlanProgress { step: steps, steps }),
        }
    }

    /// The end of a job that could not run at all.
    pub(super) fn failed(&self, reason: &str) -> TransferState {
        let name = match self.plan_steps {
            Some(_) => PLAN_NAME,
            None => TRANSFER_NAME,
        };
        let progress = Progress {
            failures: vec![job_failure(name, reason)],
            ..Progress::default()
        };
        self.finished(&self.first, progress)
    }
}

fn step_of(step: &PlanRequestStep) -> MoveStep<'_> {
    MoveStep {
        from: &step.from,
        to: &step.to,
        item_ids: &step.item_ids,
    }
}

/// A failure that is about no item in particular.
fn job_failure(name: impl Into<String>, reason: impl Into<String>) -> TransferFailure {
    TransferFailure {
        item_id: String::new(),
        name: name.into(),
        reason: reason.into(),
    }
}

impl GcTask {
    pub(super) async fn run_moves(&mut self, moves: &Moves) {
        let context = Arc::clone(&self.context);
        let mut progress = Progress::default();
        self.run_step(moves, &moves.first, 1, &mut progress).await;
        let mut last = None;
        for (step, request) in (2..).zip(&moves.later) {
            if progress.cancelled || context.is_transfer_cancelled() {
                progress.cancelled = true;
                break;
            }
            let prepared = match self.events.lost() {
                Some(lost) => Err(UserFacingError::conflict(lost.0)),
                None => context.prepare(step_of(request)),
            };
            match prepared {
                Ok(prepared) => {
                    self.run_step(moves, &prepared, step, &mut progress).await;
                    last = Some(prepared);
                }
                Err(error) => {
                    let steps = moves.plan_steps.unwrap_or(step);
                    let name = format!("Step {step} of {steps}");
                    progress.failures.push(job_failure(name, error.message));
                }
            }
        }
        let last = last.as_ref().unwrap_or(&moves.first);
        context
            .snapshot
            .set_transfer(moves.finished(last, progress));
    }

    /// Runs one prepared move and resyncs both ends from the GC so cached counts are
    /// authoritative.
    async fn run_step(
        &mut self,
        moves: &Moves,
        prepared: &PreparedTransfer,
        step: u32,
        progress: &mut Progress,
    ) {
        let context = Arc::clone(&self.context);
        let before = progress.done;
        let item_ids: Vec<ItemId> = prepared.items.iter().map(|item| item.id).collect();
        let find = |id| {
            prepared
                .items
                .iter()
                .find(|item: &&Arc<GcItem>| item.id == id)
        };
        let job = TransferJob {
            gc: &self.live.client,
            from: prepared.from,
            to: prepared.to,
            item_ids: &item_ids,
            name_of: &|id| find(id).map_or_else(|| id.to_string(), |item| (context.name_of)(item)),
            on_progress: &|done| {
                let state = moves.running(prepared, step, before + done);
                context.snapshot.set_transfer(state);
            },
            is_cancelled: &|| context.is_transfer_cancelled(),
        };
        let outcome = job.run(&mut self.events).await;
        if let Err(error) = self.resync(prepared, &outcome).await {
            tracing::warn!(%error, "could not re-read a storage unit after a transfer");
        }
        progress.done += outcome.done;
        progress.failures.extend(outcome.failures);
        progress.cancelled |= outcome.cancelled;
    }

    async fn resync(
        &mut self,
        prepared: &PreparedTransfer,
        outcome: &TransferOutcome,
    ) -> Result<(), LoadError> {
        if let Place::Unit(unit) = prepared.from {
            let left = prepared
                .source_count
                .saturating_sub(outcome.removed_from_unit);
            self.reload_after_move(unit, left).await?;
        }
        if let Place::Unit(unit) = prepared.to {
            self.reload_after_move(unit, prepared.destination_count + outcome.added_to_unit)
                .await?;
        }
        Ok(())
    }
}

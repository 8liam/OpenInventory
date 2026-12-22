use serde::{Deserialize, Serialize};

use crate::items::types::ItemView;
use crate::storage::types::StorageUnit;
use crate::utils::string_enum;

string_enum! {
    /// What part of an item a condition looks at.
    pub enum ConditionKind {
        Category = "category",
        Rarity = "rarity",
        Collection = "collection",
        Name = "name",
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RuleCondition {
    pub kind: ConditionKind,
    pub value: String,
}

/// Every condition must match (AND). The first rule that matches an item decides where it goes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OrganiserRule {
    pub id: String,
    pub target_unit_id: String,
    pub conditions: Vec<RuleCondition>,
}

/// What a plan needs to know about an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlannerItem<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub market_hash_name: Option<&'a str>,
    pub custom_name: Option<&'a str>,
    pub category: &'a str,
    pub rarity_name: Option<&'a str>,
    pub collections: &'a [String],
    pub location_id: &'a str,
}

impl<'a> From<&'a ItemView> for PlannerItem<'a> {
    fn from(item: &'a ItemView) -> Self {
        Self {
            id: &item.id,
            name: &item.name,
            market_hash_name: item.market_hash_name.as_deref(),
            custom_name: item.custom_name.as_deref(),
            category: &item.category,
            rarity_name: item.rarity_name.as_deref(),
            collections: &item.collections,
            location_id: &item.location_id,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct PlanInput<'a> {
    pub items: &'a [PlannerItem<'a>],
    /// Units with the live counts the GC reports; the capacity maths starts from those.
    pub units: &'a [StorageUnit],
    pub rules: &'a [OrganiserRule],
}

impl<'a> PlanInput<'a> {
    pub(super) fn unit(&self, id: &str) -> Option<&'a StorageUnit> {
        self.units.iter().find(|unit| unit.id == id)
    }
}

/// One GC-confirmed batch for the existing transfer machinery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanStep {
    pub from: String,
    pub to: String,
    pub from_name: String,
    pub to_name: String,
    pub item_ids: Vec<String>,
    /// Unit to unit: every item passes through the inventory.
    pub via_inventory: bool,
}

string_enum! {
    pub enum ProblemKind {
        UnitNotLoaded = "unit-not-loaded",
        TargetMissing = "target-missing",
        TargetFull = "target-full",
        SwapBlocked = "swap-blocked",
    }
}

string_enum! {
    pub enum ProblemSeverity {
        /// The plan can't be trusted or run until the user fixes it.
        Error = "error",
        /// Part of the plan can't be done; the rest can still run.
        Warning = "warning",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanProblem {
    UnitNotLoaded {
        unit_id: String,
        unit_name: String,
    },
    TargetMissing {
        rule_id: String,
    },
    TargetFull {
        unit_id: String,
        unit_name: String,
        /// Matching items left where they are because the unit has no room.
        unplaced: usize,
    },
    SwapBlocked {
        /// Items that could only move once units, all full, had swapped.
        unplaced: usize,
    },
}

impl PlanProblem {
    pub const fn kind(&self) -> ProblemKind {
        match self {
            Self::UnitNotLoaded { .. } => ProblemKind::UnitNotLoaded,
            Self::TargetMissing { .. } => ProblemKind::TargetMissing,
            Self::TargetFull { .. } => ProblemKind::TargetFull,
            Self::SwapBlocked { .. } => ProblemKind::SwapBlocked,
        }
    }

    /// Errors block execution; warnings are shown in the preview and the rest still runs.
    pub const fn severity(&self) -> ProblemSeverity {
        match self {
            Self::UnitNotLoaded { .. } | Self::TargetMissing { .. } => ProblemSeverity::Error,
            Self::TargetFull { .. } | Self::SwapBlocked { .. } => ProblemSeverity::Warning,
        }
    }
}

/// How a plan changes one unit. Counts are signed because a unit's reported count can lag behind
/// the items listed in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitChange {
    pub unit_id: String,
    pub name: String,
    pub before: i64,
    pub after: i64,
    pub incoming: usize,
    pub outgoing: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleReport {
    pub rule_id: String,
    /// Items this rule claimed (first match wins).
    pub matched: usize,
    pub already_in_place: usize,
    pub moving: usize,
    pub unplaced: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MovePlan {
    pub steps: Vec<PlanStep>,
    pub items_to_move: usize,
    /// Individual GC add/remove actions the plan will issue.
    pub gc_actions: usize,
    pub unit_changes: Vec<UnitChange>,
    pub rule_reports: Vec<RuleReport>,
    pub problems: Vec<PlanProblem>,
    /// True when an error-level problem stops the plan from running.
    pub blocked: bool,
    /// True when there is something to move and no error-level problem.
    pub executable: bool,
}

/// One step of a [`PlanRequest`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanRequestStep {
    pub from: String,
    pub to: String,
    pub item_ids: Vec<String>,
}

/// Steps of the plan-execution request; the server re-checks every step against live state.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanRequest {
    pub steps: Vec<PlanRequestStep>,
}

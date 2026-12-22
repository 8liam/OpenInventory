//! The Cases page's response. Fields are in the order the server writes them.

use serde::{Deserialize, Serialize};

use crate::utils::string_enum;

string_enum! {
    /// The kinds of inventory-history event the Cases page can break down, in pill order.
    pub enum OpeningKind {
        Case = "case",
        Souvenir = "souvenir",
        Capsule = "capsule",
        TradeUp = "tradeUp",
        Drop = "drop",
    }
}

string_enum! {
    /// A rarity a weapon case can drop.
    pub enum CaseTier {
        MilSpec = "milSpec",
        Restricted = "restricted",
        Classified = "classified",
        Covert = "covert",
        Gold = "gold",
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct RaritySlice {
    pub label: String,
    /// Six hex digits, no `#`.
    pub color: String,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaseRarityStat {
    pub key: CaseTier,
    #[serde(flatten)]
    pub slice: RaritySlice,
    /// Openings after the latest drop of this exact tier, or all openings if never pulled.
    pub since_last: u32,
    pub has_drop: bool,
    /// An opening of unknown rarity after this tier's last confirmed pull makes the streak an
    /// upper bound.
    pub uncertain: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PulledItem {
    pub name: String,
    pub image_url: Option<String>,
    pub color: Option<String>,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaseOpening {
    pub item_name: String,
    pub image_url: Option<String>,
    pub color: Option<String>,
    pub is_stat_trak: bool,
    pub is_gold: bool,
    pub case_name: Option<String>,
    pub opened_at: i64,
}

/// How many events of each kind the history holds, for the kind pills.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct KindCounts {
    pub case: u32,
    pub souvenir: u32,
    pub capsule: u32,
    pub trade_up: u32,
    pub drop: u32,
}

impl KindCounts {
    pub const fn get(&self, kind: OpeningKind) -> u32 {
        match kind {
            OpeningKind::Case => self.case,
            OpeningKind::Souvenir => self.souvenir,
            OpeningKind::Capsule => self.capsule,
            OpeningKind::TradeUp => self.trade_up,
            OpeningKind::Drop => self.drop,
        }
    }
}

/// Openings in one calendar month (`2026-01`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MonthCount {
    pub month: String,
    pub count: u32,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CaseStats {
    pub kind: OpeningKind,
    pub kind_counts: KindCounts,
    /// Events of the selected kind.
    pub total: u32,
    pub gold: u32,
    pub stat_trak: u32,
    pub first_opened_at: Option<i64>,
    pub last_opened_at: Option<i64>,
    /// Cases opened since the last gold drop (all of them if none yet); `None` with no cases.
    pub cases_since_gold: Option<u32>,
    /// How many cases it took to hit the first gold, counting that one; `None` if none yet.
    pub cases_to_first_gold: Option<u32>,
    pub rarity: Vec<RaritySlice>,
    /// Every case rarity, including tiers with no recorded pull. Empty for other event kinds.
    pub case_rarities: Vec<CaseRarityStat>,
    /// The rarest pulls of this kind, rarest first (newest first among equals).
    pub rarest: Vec<CaseOpening>,
    pub top_items: Vec<PulledItem>,
    pub top_cases: Vec<PulledItem>,
    /// Cases opened per calendar month, oldest first.
    pub per_month: Vec<MonthCount>,
    pub recent: Vec<CaseOpening>,
}

string_enum! {
    pub enum HistorySyncState {
        Idle = "idle",
        Running = "running",
        Error = "error",
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistorySyncStatus {
    pub state: HistorySyncState,
    pub pages: u32,
    pub events: u32,
    /// True once the oldest page has been reached at least once.
    pub complete: bool,
    pub message: Option<String>,
    pub last_sync_at: Option<i64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CasesResponse {
    pub stats: CaseStats,
    pub sync: HistorySyncStatus,
}

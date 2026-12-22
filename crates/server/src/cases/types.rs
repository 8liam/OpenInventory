use oi_core::cases::types::OpeningKind;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// One page of the account's inventory history, as returned by the community endpoint.
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct HistoryPage {
    pub html: String,
    /// Item descriptions per app id, keyed `classid_instanceid`. Kept loose because Steam sends
    /// `[]` in place of an empty object.
    #[serde(default)]
    pub descriptions: Value,
    /// Where the next (older) page starts; absent on the last page.
    pub cursor: Option<HistoryCursor>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryCursor {
    pub time: i64,
    pub time_frac: i64,
    pub s: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryItem {
    pub name: String,
    /// Steam economy image path; expand with the usual size suffix.
    pub icon: Option<String>,
    /// Rarity colour as 6 hex digits, no `#`.
    pub color: Option<String>,
    /// Internal type tag, e.g. CSGO_Type_WeaponCase.
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub wear: Option<String>,
    pub stat_trak: bool,
    pub collection: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEvent {
    /// Stable Steam id of the event, shared by all its items.
    pub id: String,
    /// Epoch ms, minute precision.
    pub occurred_at: i64,
    pub description: String,
    pub lost: Vec<HistoryItem>,
    pub gained: Vec<HistoryItem>,
}

/// Persisted progress of reading the history backwards from now.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryProgress {
    /// True once a pass has reached the oldest page; only then may a sync stop at known events.
    pub complete: bool,
    /// The oldest page boundary reached so far, to resume an interrupted first pass.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resume_from: Option<HistoryCursor>,
    pub updated_at: i64,
}

/// What an event represents; `None` is anything the Cases page does not count.
pub type EventKind = Option<OpeningKind>;

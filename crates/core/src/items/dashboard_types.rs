//! The overview page's response. Fields are in the order the server writes them.

use serde::{Deserialize, Serialize};

use crate::utils::js_number;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Slice {
    pub label: String,
    #[serde(serialize_with = "js_number::serialize")]
    pub value: f64,
    pub count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Holding {
    pub name: String,
    pub image_url: Option<String>,
    pub rarity_color: Option<String>,
    pub count: u32,
    #[serde(serialize_with = "js_number::serialize")]
    pub unit_price: f64,
    #[serde(serialize_with = "js_number::serialize")]
    pub total_value: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LocationSlice {
    pub id: String,
    #[serde(flatten)]
    pub slice: Slice,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryPoint {
    pub taken_at: i64,
    #[serde(serialize_with = "js_number::serialize")]
    pub total_value: f64,
    #[serde(serialize_with = "js_number::serialize")]
    pub inventory_value: f64,
    #[serde(serialize_with = "js_number::serialize")]
    pub storage_value: f64,
}

/// Value change over each window; `None` when the history is too short.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct ValueChange {
    #[serde(serialize_with = "js_number::serialize_option")]
    pub day: Option<f64>,
    #[serde(serialize_with = "js_number::serialize_option")]
    pub week: Option<f64>,
    #[serde(serialize_with = "js_number::serialize_option")]
    pub month: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FloatHighlight {
    /// The item's row key, unique across accounts and locations.
    pub id: String,
    pub name: String,
    #[serde(serialize_with = "js_number::serialize")]
    pub wear: f64,
    pub image_url: Option<String>,
    pub rarity_color: Option<String>,
    #[serde(serialize_with = "js_number::serialize_option")]
    pub price: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardInsights {
    pub lowest_floats: Vec<FloatHighlight>,
    pub highest_floats: Vec<FloatHighlight>,
    /// Items you own several copies of, biggest first.
    pub stacks: Vec<Holding>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardTotals {
    #[serde(serialize_with = "js_number::serialize")]
    pub value: f64,
    pub item_count: u32,
    #[serde(serialize_with = "js_number::serialize")]
    pub inventory_value: f64,
    #[serde(serialize_with = "js_number::serialize")]
    pub storage_value: f64,
    /// Market value of charms attached to weapons; already excluded from `value`.
    #[serde(serialize_with = "js_number::serialize")]
    pub charms_value: f64,
    pub units_loaded: u32,
    pub units_total: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    pub currency: String,
    pub price_updated_at: Option<i64>,
    pub totals: DashboardTotals,
    pub change: ValueChange,
    pub history: Vec<HistoryPoint>,
    pub by_category: Vec<Slice>,
    pub by_rarity: Vec<Slice>,
    pub by_wear: Vec<Slice>,
    pub by_location: Vec<LocationSlice>,
    pub top_holdings: Vec<Holding>,
    pub insights: DashboardInsights,
}

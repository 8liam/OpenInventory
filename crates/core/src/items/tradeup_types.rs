//! Trade-up responses (the second half of `item.types.ts`).

use serde::de::{DeserializeOwned, Error as _};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use serde_json::{Map, Value};

use super::types::ItemView;
use crate::utils::{js_number, string_enum};

/// An answer that may be refused with a reason to show. On the wire: `{ ok: false, reason }`, or
/// `{ ok: true, ...answer }`.
#[derive(Clone, Debug, PartialEq)]
pub enum Refusable<T> {
    Refused { reason: String },
    Ready(T),
}

const OK_KEY: &str = "ok";

#[derive(Serialize)]
struct RefusedWire<'a> {
    ok: bool,
    reason: &'a str,
}

#[derive(Serialize)]
struct ReadyWire<'a, T> {
    ok: bool,
    #[serde(flatten)]
    answer: &'a T,
}

impl<T: Serialize> Serialize for Refusable<T> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Self::Refused { reason } => RefusedWire { ok: false, reason }.serialize(serializer),
            Self::Ready(answer) => ReadyWire { ok: true, answer }.serialize(serializer),
        }
    }
}

impl<'de, T: DeserializeOwned> Deserialize<'de> for Refusable<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Refusal {
            reason: String,
        }
        let fields = Map::deserialize(deserializer)?;
        match fields.get(OK_KEY).and_then(Value::as_bool) {
            Some(true) => serde_json::from_value(Value::Object(fields)).map(Self::Ready),
            Some(false) => serde_json::from_value(Value::Object(fields))
                .map(|Refusal { reason }| Self::Refused { reason }),
            None => return Err(D::Error::custom("expected a boolean `ok`")),
        }
        .map_err(D::Error::custom)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeUpOutcome {
    pub name: String,
    pub image_url: Option<String>,
    pub rarity_color: Option<String>,
    #[serde(serialize_with = "js_number::serialize")]
    pub probability: f64,
    #[serde(serialize_with = "js_number::serialize_option")]
    pub float: Option<f64>,
    pub wear_name: String,
    #[serde(serialize_with = "js_number::serialize_option")]
    pub price: Option<f64>,
}

/// Skins of one rarity that can go into a trade-up, cheapest first.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeUpCandidates {
    pub rarity_id: String,
    pub input_count: u32,
    pub candidates: Vec<ItemView>,
    pub currency: String,
}
pub type TradeUpCandidatesResponse = Refusable<TradeUpCandidates>;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeUpOdds {
    pub input_count: u32,
    pub selected: u32,
    /// Chance the result is worth more than the inputs cost.
    #[serde(serialize_with = "js_number::serialize")]
    pub chance_to_profit: f64,
    #[serde(serialize_with = "js_number::serialize")]
    pub average_float: f64,
    #[serde(serialize_with = "js_number::serialize")]
    pub input_cost: f64,
    #[serde(serialize_with = "js_number::serialize")]
    pub expected_value: f64,
    pub outcomes: Vec<TradeUpOutcome>,
    pub currency: String,
}
pub type TradeUpOddsResponse = Refusable<TradeUpOdds>;

string_enum! {
    /// The finder's StatTrak filter (`statTrak=` on the finder request).
    pub enum TradeUpStatTrakFilter {
        All = "all",
        Normal = "normal",
        StatTrak = "stattrak",
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TradeUpFinderOptions {
    pub rarity_id: String,
    pub stat_trak: TradeUpStatTrakFilter,
    pub include_storage: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TradeUpFinderResult {
    pub input_ids: Vec<String>,
    pub inputs: Vec<ItemView>,
    #[serde(serialize_with = "js_number::serialize")]
    pub input_cost: f64,
    #[serde(serialize_with = "js_number::serialize")]
    pub expected_value: f64,
    #[serde(serialize_with = "js_number::serialize")]
    pub profit: f64,
    pub odds: TradeUpOddsResponse,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TradeUpFinderResponse {
    pub results: Vec<TradeUpFinderResult>,
    pub currency: String,
    pub searched: u32,
}

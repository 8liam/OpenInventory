use indexmap::IndexMap;
use oi_core::utils::js_number;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::feed::UsdPrice;
use crate::json::JsNumber;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PriceEntry {
    #[serde(serialize_with = "js_number::serialize")]
    pub price: f64,
    /// Doppler-family prices by phase ("Phase 1", "Ruby", ...), when the feed splits them out.
    /// Boxed: few entries have any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    phases: Option<Box<IndexMap<String, JsNumber>>>,
}

/// Prices of one marketplace in one currency. Stored as
/// `{"fetchedAt":0,"entries":[["name",{"price":1}]]}`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PriceBook {
    /// Epoch ms.
    pub fetched_at: i64,
    /// In feed order.
    #[serde(
        rename = "entries",
        serialize_with = "write_entries",
        deserialize_with = "read_entries"
    )]
    by_name: IndexMap<String, PriceEntry>,
}

fn write_entries<S: Serializer>(
    entries: &IndexMap<String, PriceEntry>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.collect_seq(entries)
}

fn read_entries<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<IndexMap<String, PriceEntry>, D::Error> {
    let entries: Vec<(String, PriceEntry)> = Vec::deserialize(deserializer)?;
    Ok(entries.into_iter().collect())
}

impl PriceBook {
    pub(super) fn convert(feed: &[UsdPrice], rate: f64, fetched_at: i64) -> Self {
        let entries = feed.iter().map(|usd| {
            let phases = usd.phases.iter();
            let phases: IndexMap<_, _> = phases
                .map(|(phase, price)| (phase.clone(), JsNumber(price * rate)))
                .collect();
            let entry = PriceEntry {
                price: usd.price * rate,
                phases: (!phases.is_empty()).then(|| Box::new(phases)),
            };
            (usd.name.clone(), entry)
        });
        Self {
            fetched_at,
            by_name: entries.collect(),
        }
    }

    pub fn len(&self) -> usize {
        self.by_name.len()
    }

    pub fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }

    pub fn price(&self, market_hash_name: &str) -> Option<f64> {
        Some(self.by_name.get(market_hash_name)?.price)
    }

    /// The price of one phase of a Doppler, or of the item when the feed doesn't tell them apart.
    pub fn phase_price(&self, market_hash_name: &str, phase: Option<&str>) -> Option<f64> {
        let entry = self.by_name.get(market_hash_name)?;
        let phases = entry.phases.as_ref();
        let exact = phase.and_then(|phase| Some(phases?.get(phase)?.0));
        Some(exact.unwrap_or(entry.price))
    }
}

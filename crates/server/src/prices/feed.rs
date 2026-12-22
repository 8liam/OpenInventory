//! Reading the files the prices come from. Each marketplace's feed has a shape of its own.

use std::fmt;

use oi_core::settings::config::Marketplace;
use serde::de::{Deserializer, MapAccess, Visitor};
use serde_json::{Map, Value};

use crate::http::FetchResponse;

/// Currency code to its rate against the dollar, as far as the values are numbers.
pub(super) type Rates = Map<String, Value>;

/// One item's price in dollars, before conversion.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct UsdPrice {
    pub name: String,
    pub price: f64,
    /// Doppler-family prices by phase; empty when the feed gives none.
    pub phases: Vec<(String, f64)>,
}

pub(super) fn rate_of(rates: &Rates, currency: &str) -> Option<f64> {
    rates.get(currency).and_then(as_price)
}

fn as_price(value: &Value) -> Option<f64> {
    value
        .as_f64()
        .filter(|price| price.is_finite() && *price > 0.0)
}

fn price_at(raw: &Value, path: &[&str]) -> Option<f64> {
    as_price(at(raw, path)?)
}

fn at<'a>(raw: &'a Value, path: &[&str]) -> Option<&'a Value> {
    path.iter().try_fold(raw, |value, key| value.get(*key))
}

/// The one of a feed's prices that we show.
fn price_of(marketplace: Marketplace, raw: &Value) -> Option<f64> {
    let price = |path: &[&str]| price_at(raw, path);
    match marketplace {
        Marketplace::Skinport => price(&["starting_at"]),
        Marketplace::Steam => price(&["last_24h"])
            .or_else(|| price(&["last_7d"]))
            .or_else(|| price(&["last_30d"])),
        Marketplace::Buff163 => price(&["starting_at", "price"]),
        Marketplace::Csfloat => price(&["price"]).or_else(|| price(&["starting_at", "price"])),
        Marketplace::Csmoney | Marketplace::Lisskins => price(&["price"]),
        Marketplace::Youpin => as_price(raw),
    }
}

/// Where a feed keeps Doppler-family phase prices, if it lists them.
fn phases_of(marketplace: Marketplace, raw: &Value) -> Option<&Value> {
    let nested = || at(raw, &["starting_at", "doppler"]).filter(|phases| !phases.is_null());
    match marketplace {
        Marketplace::Csfloat => nested().or_else(|| raw.get("doppler")),
        Marketplace::Buff163 => nested(),
        Marketplace::Csmoney => raw.get("doppler"),
        Marketplace::Skinport
        | Marketplace::Steam
        | Marketplace::Youpin
        | Marketplace::Lisskins => None,
    }
}

fn usd_price(marketplace: Marketplace, name: String, raw: &Value) -> Option<UsdPrice> {
    let price = price_of(marketplace, raw)?;
    let phases = phases_of(marketplace, raw).and_then(Value::as_object);
    let phases = phases
        .into_iter()
        .flatten()
        .filter_map(|(phase, value)| Some((phase.clone(), as_price(value)?)))
        .collect();
    Some(UsdPrice {
        name,
        price,
        phases,
    })
}

/// Reads one item at a time, so the whole feed is never held as loose JSON.
struct FeedVisitor(Marketplace);

impl<'de> Visitor<'de> for FeedVisitor {
    type Value = Vec<UsdPrice>;

    fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("prices by item name")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut feed: A) -> Result<Self::Value, A::Error> {
        let mut prices = Vec::new();
        while let Some((name, raw)) = feed.next_entry::<String, Value>()? {
            prices.extend(usd_price(self.0, name, &raw));
        }
        Ok(prices)
    }
}

pub(super) fn read_feed(
    response: &FetchResponse,
    marketplace: Marketplace,
) -> serde_json::Result<Vec<UsdPrice>> {
    let text = response.text();
    let mut reader = serde_json::Deserializer::from_str(&text);
    let prices = reader.deserialize_map(FeedVisitor(marketplace))?;
    reader.end()?;
    Ok(prices)
}

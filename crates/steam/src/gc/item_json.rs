//! How JavaScript writes the values of an item that serde would write differently.

use serde::de::{Error as _, Unexpected};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use time::OffsetDateTime;
use time::format_description::BorrowedFormatItem;
use time::format_description::well_known::Rfc3339;
use time::macros::format_description;

use super::item::{GcTime, ItemId, ValueBytes};

/// `Date.toISOString()`.
const ISO_FORMAT: &[BorrowedFormatItem<'_>] =
    format_description!("[year]-[month]-[day]T[hour]:[minute]:[second].000Z");

/// Integers above this lose precision in a double, so they are left to the float formatter.
const MAX_SAFE_INTEGER: f64 = 9_007_199_254_740_991.0;

/// JavaScript has one number type and writes whole ones without a decimal point.
pub(super) fn number<S: Serializer>(value: &Option<f64>, serializer: S) -> Result<S::Ok, S::Error> {
    match value {
        Some(value) if value.fract() == 0.0 && value.abs() <= MAX_SAFE_INTEGER => {
            serializer.serialize_i64(*value as i64)
        }
        other => other.serialize(serializer),
    }
}

impl Serialize for ItemId {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for ItemId {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        text.parse()
            .map_err(|_| D::Error::invalid_value(Unexpected::Str(&text), &"an item id"))
    }
}

impl Serialize for GcTime {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let date =
            OffsetDateTime::from_unix_timestamp(self.0).map_err(serde::ser::Error::custom)?;
        serializer.serialize_str(&date.format(ISO_FORMAT).map_err(serde::ser::Error::custom)?)
    }
}

impl<'de> Deserialize<'de> for GcTime {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        let date = OffsetDateTime::parse(&text, &Rfc3339).map_err(D::Error::custom)?;
        Ok(Self(date.unix_timestamp()))
    }
}

#[derive(Serialize, Deserialize)]
#[serde(tag = "type", rename = "Buffer")]
struct BufferJson<T> {
    data: T,
}

impl Serialize for ValueBytes {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        BufferJson { data: &self.0 }.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for ValueBytes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        BufferJson::deserialize(deserializer).map(|buffer| Self(buffer.data))
    }
}

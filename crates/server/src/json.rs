//! JSON as the TypeScript server writes it.

use oi_core::utils::js_number;
use serde::{Deserialize, Serialize};

/// A number inside a list or map, where a field attribute cannot reach.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub(crate) struct JsNumber(#[serde(serialize_with = "js_number::serialize")] pub(crate) f64);

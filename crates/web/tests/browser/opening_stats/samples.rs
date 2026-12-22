//! The data of `tools/goldens/opening-stats.cases.tsx`.

use oi_core::cases::types::{CaseStats, CasesResponse, KindCounts};
use std::collections::HashMap;

const DATA: &str = include_str!("../../../tools/goldens/data/cases.json");

pub fn response(name: &str) -> CasesResponse {
    let mut all: HashMap<String, CasesResponse> = serde_json::from_str(DATA).unwrap();
    all.remove(name).unwrap()
}

pub fn stats(name: &str) -> CaseStats {
    response(name).stats
}

pub const COUNTS: KindCounts = KindCounts {
    case: 5,
    souvenir: 1200,
    capsule: 0,
    trade_up: 2,
    drop: 3,
};
